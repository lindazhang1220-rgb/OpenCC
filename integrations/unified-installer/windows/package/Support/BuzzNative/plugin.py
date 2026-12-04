"""Connect the shared OpenCC window to the current Buzz history."""

import hashlib
import json
import logging
import os
import re
import secrets
import stat
import sys
import time
from itertools import islice
from pathlib import Path
from uuid import UUID, uuid4

from PyQt6.QtCore import QLocale, QObject, QProcess, QProcessEnvironment, QTimer
from PyQt6.QtNetwork import QHostAddress, QTcpServer
from PyQt6.QtWidgets import QMessageBox

from buzz.locale import _
import math
from buzz.transcriber.transcriber import LANGUAGES, Segment


MAX_FRAME = 8 * 1024 * 1024


class SourceChanged(ValueError):
    pass


class OpenCCSession:
    def __init__(self, service, refresh):
        self.service = service
        self.refresh = refresh
        self.session_id = uuid4().hex
        self.document_id = uuid4().hex
        self.revision = uuid4().hex
        self.media = None
        self.media_identity = None
        self.receipts = {}

    def snapshot(self):
        return {
            "sourceSessionId": self.session_id,
            "documentId": self.document_id,
            "documentRevision": self.revision,
            "visible": {
                "media": {"mode": "file", "filePath": str(self.media)} if self.media else None
            },
            "capabilities": {
                "createNewDocument": True,
                "safeAutoApply": False,
                "safeAutoTranslate": False,
            },
        }

    def select_media(self, payload):
        self._check_revision(payload)
        name = payload.get("path")
        if not isinstance(name, str) or not Path(name).is_absolute():
            raise ValueError("Choose a local media file.")
        media = Path(name).resolve(strict=True)
        identity = self._stat_identity(media)
        self.media, self.media_identity = media, identity
        self.revision = uuid4().hex
        return self.snapshot()

    def apply(self, operation, payload):
        operation_id = UUID(operation)
        if operation_id.hex != operation.replace("-", "").lower():
            raise ValueError("Invalid OpenCC operation.")
        fingerprint = hashlib.sha256(
            json.dumps(payload, ensure_ascii=True, sort_keys=True, separators=(",", ":"), allow_nan=False).encode("ascii")
        ).digest()
        if operation_id in self.receipts:
            previous, receipt = self.receipts[operation_id]
            if previous != fingerprint:
                raise SourceChanged("This operation already saved a different Buzz result.")
            return {**receipt, "operationId": operation}
        self._check_revision(payload)
        transcript = payload.get("transcript")
        digest = payload.get("resultDigest")
        if (
            payload.get("target") != "new-document" or not self.media
            or "automatic" in payload
            or payload.get("sourceMediaPath") != str(self.media)
            or not isinstance(transcript, dict)
            or not isinstance(digest, str) or not re.fullmatch(r"[0-9a-f]{64}", digest)
        ):
            raise ValueError("Invalid OpenCC history request.")
        identity = transcript.get("inputIdentity")
        if not isinstance(identity, dict) or identity.get("sourceSessionId") != self.session_id:
            raise SourceChanged("The result belongs to a different source session.")
        time_base = transcript.get("timeBase")
        if time_base != "source-media-absolute" and (
            time_base != "normalized-input-relative" or identity.get("clipStartMs") != 0
        ):
            raise ValueError("The OpenCC result does not use the source media time base.")
        try:
            current_identity = self._stat_identity(self.media)
        except (OSError, ValueError) as error:
            raise SourceChanged("The source media is no longer available.") from error
        if current_identity != self.media_identity:
            raise SourceChanged("The source media changed after it was selected.")

        save_transcript(self.service, operation_id, self.media, transcript, payload.get("outputTranslated") is True)
        receipt = {
            "status": "applied", "operationId": operation, "displayed": True, "persisted": True,
            "afterDocumentId": str(operation_id), "afterRevision": self.revision,
        }
        self.receipts[operation_id] = (fingerprint, receipt)
        self.refresh()
        return receipt

    def query(self, payload):
        if payload.get("sourceSessionId") != self.session_id:
            raise SourceChanged("The OpenCC session changed.")
        operation = payload.get("targetOperationId")
        if not isinstance(operation, str):
            raise ValueError("Missing OpenCC operation.")
        saved = self.receipts.get(UUID(operation))
        if saved:
            return {"state": "applied", "operationId": operation, "receipt": saved[1]}
        return {"state": "not_found", "operationId": operation}

    def _check_revision(self, payload):
        if payload.get("documentId") != self.document_id or payload.get("documentRevision") != self.revision:
            raise SourceChanged("The OpenCC source changed. Keep the result or choose the media again.")

    @staticmethod
    def _stat_identity(media):
        value = media.stat()
        if not stat.S_ISREG(value.st_mode) or value.st_size < 1:
            raise ValueError("Choose a regular media file.")
        return value.st_dev, value.st_ino, value.st_size, value.st_mtime_ns


class OpenCCWindow(QObject):
    def __init__(self, main_window, executable):
        super().__init__(main_window)
        self.main_window = main_window
        self.executable = Path(executable)
        self.server = QTcpServer(self)
        self.server.newConnection.connect(self._accept)
        self.process = QProcess(self)
        if path := os.environ.get("BUZZ_OPENCC_WINDOW_DIAGNOSTICS"):
            self.diagnostics = Path(path)
            self.process.setProcessChannelMode(QProcess.ProcessChannelMode.SeparateChannels)
            self.process.readyReadStandardError.connect(self._collect_child_error)
        else:
            self.diagnostics = None
            self.process.setProcessChannelMode(QProcess.ProcessChannelMode.ForwardedErrorChannel)
        self.process.errorOccurred.connect(self._process_error)
        self.process.finished.connect(self._process_finished)
        self.socket = None
        self.session = None
        self.authenticated = False
        self.closing = False
        self.token = ""
        self.launch_started = 0
        self.authentication_timeout = QTimer(self, singleShot=True)
        self.authentication_timeout.timeout.connect(self._failed_to_connect)

    def open(self):
        if self.process.state() != QProcess.ProcessState.NotRunning:
            return
        if not self.executable.is_absolute() or not self.executable.is_file():
            self._show_error(_("The OpenCC application could not be found."))
            return
        if not self.server.listen(QHostAddress(QHostAddress.SpecialAddress.LocalHost), 0):
            self._show_error(_("Could not open the OpenCC connection."))
            return
        self.closing = False
        self.authenticated = False
        self.launch_started = time.monotonic_ns()
        self.session = OpenCCSession(self.main_window.transcription_service, self.main_window.table_widget.refresh_all)
        self.token = secrets.token_hex(32)
        environment = QProcessEnvironment.systemEnvironment()
        environment.insert("OPENCC_BUZZ_TOKEN", self.token)
        if sys.platform == "darwin" and (login_home := os.environ.get("BUZZ_OPENCC_LOGIN_HOME")):
            environment.insert("HOME", login_home)
            environment.remove("CFFIXED_USER_HOME")
        self.process.setProcessEnvironment(environment)
        self.process.setProgram(str(self.executable))
        self.process.setWorkingDirectory(str(self.executable.parent))
        self.process.setArguments([
            "--buzz-host", str(self.server.serverPort()), "--buzz-session", self.session.session_id,
        ])
        self.authentication_timeout.start(15_000)
        self._diagnose("opening")
        self.process.start()

    def close(self):
        self.closing = True
        self.authentication_timeout.stop()
        self.server.close()
        if self.socket is not None:
            socket, self.socket = self.socket, None
            socket.abort()
            socket.deleteLater()
        if self.process.state() != QProcess.ProcessState.NotRunning:
            if not self.process.waitForFinished(750):
                self.process.terminate()
                if not self.process.waitForFinished(750):
                    self.process.kill()
                    self.process.waitForFinished(750)

    def _accept(self):
        while self.server.hasPendingConnections():
            socket = self.server.nextPendingConnection()
            if self.socket is not None:
                socket.abort()
                socket.deleteLater()
                continue
            self.socket = socket
            self._diagnose("connected")
            socket.setReadBufferSize(MAX_FRAME)
            socket.readyRead.connect(self._read_frames)
            socket.disconnected.connect(self._disconnect)
            self._read_frames()

    def _read_frames(self):
        socket = self.socket
        while socket is not None and socket.canReadLine():
            raw = bytes(socket.readLine(MAX_FRAME + 1))
            try:
                if len(raw) > MAX_FRAME or not raw.endswith(b"\n"):
                    raise ValueError("Oversized OpenCC frame.")
                frame = json.loads(raw.decode("utf-8"))
                if not isinstance(frame, dict) or frame.get("protocolVersion") != 1 or frame.get("sessionId") != self.session.session_id:
                    raise ValueError("Invalid OpenCC frame.")
                output = self._handle(frame)
                data = json.dumps(output, ensure_ascii=False, allow_nan=False).encode("utf-8") + b"\n"
                if len(data) > MAX_FRAME or socket.write(data) != len(data):
                    raise ValueError("Failed to send the OpenCC response.")
            except (TypeError, ValueError, UnicodeError) as error:
                self._diagnose("invalid-frame", error=type(error).__name__)
                socket.abort()
                return
        if socket is not None and socket.bytesAvailable() >= MAX_FRAME:
            socket.abort()

    def _handle(self, frame):
        envelope = {"protocolVersion": 1, "sessionId": self.session.session_id}
        if not self.authenticated:
            provided = frame.get("token")
            if frame.get("kind") != "buzz-connect" or not isinstance(provided, str):
                raise ValueError("Missing OpenCC handshake.")
            if not provided.isascii() or not secrets.compare_digest(provided, self.token):
                raise ValueError("OpenCC handshake failed.")
            self.authenticated = True
            self._diagnose("authenticated")
            self.token = ""
            self.server.close()
            self.authentication_timeout.stop()
            return {**envelope, "kind": "hello", "context": {
                "source": "Buzz", "sessionId": self.session.session_id,
                "locale": str(self.main_window.settings.value(
                    self.main_window.settings.Key.UI_LOCALE, QLocale().name()
                )).replace("_", "-"),
                "media": None,
            }}
        message = frame.get("messageId")
        payload = frame.get("payload")
        action = frame.get("action")
        if frame.get("kind") != "request" or not isinstance(message, str) or not isinstance(payload, dict):
            raise ValueError("Invalid OpenCC request.")
        try:
            if action == "snapshot":
                body = self.session.snapshot()
            elif action == "select-buzz-media":
                body = self.session.select_media(payload)
            elif action == "apply":
                operation = frame.get("operationId")
                if not isinstance(operation, str):
                    raise ValueError("Missing OpenCC operation.")
                body = self.session.apply(operation, payload)
            elif action == "query-apply":
                body = self.session.query(payload)
            else:
                raise ValueError("This action is unavailable in Buzz.")
            status = "ok"
        except SourceChanged as error:
            status, body = "conflict", {"error": str(error)}
        except (OSError, ValueError, TypeError, KeyError) as error:
            status, body = "unknown", {"error": str(error)}
        except Exception:
            logging.exception("Could not store the OpenCC result")
            status, body = "unknown", {"error": "Could not save the result to Buzz history."}
        self._diagnose("reply", action=action, status=status)
        return {**envelope, "kind": "response", "messageId": message, "status": status, "payload": body}

    def _disconnect(self):
        self._diagnose("disconnected", authenticated=self.authenticated)
        if self.socket is not None:
            socket, self.socket = self.socket, None
            socket.deleteLater()

    def _process_error(self, error):
        self._diagnose("process-error", error=error.name)
        if error == QProcess.ProcessError.FailedToStart and not self.closing:
            self.close()
            self._show_error(_("Could not start the OpenCC application."))

    def _failed_to_connect(self):
        self.close()
        self._show_error(_("The OpenCC window could not connect to Buzz."))

    def _process_finished(self, code, status):
        self._collect_child_error()
        self._diagnose("process-exit", code=code, status=status.name, authenticated=self.authenticated)
        if not self.closing and not self.authenticated:
            self._failed_to_connect()
        else:
            self.close()

    def _show_error(self, message):
        QMessageBox.warning(self.main_window, "OpenCC", message)

    def _collect_child_error(self):
        if self.diagnostics is None:
            return
        output = bytes(self.process.readAllStandardError())
        if output:
            self._diagnose("child-stderr", message=output[:4096].decode("utf-8", errors="replace"))

    def _diagnose(self, event, **details):
        if self.diagnostics is not None:
            try:
                with self.diagnostics.open("a", encoding="utf-8") as log:
                    elapsed_ms = (time.monotonic_ns() - self.launch_started) // 1_000_000
                    log.write(json.dumps({"event": event, "elapsedMs": elapsed_ms, **details}) + "\n")
            except OSError:
                logging.exception("Could not write OpenCC launch diagnostics")


def subtitle_rows(transcript: dict, word_level: bool):
    segments = transcript["segments"]
    for segment in segments:
        speaker = segment.get("speaker_id") or ""
        if word_level:
            words = segment.get("words")
            if not words:
                raise ValueError("The OpenCC route did not supply requested word timestamps")
            rows = ((word, "word") for word in words)
        else:
            rows = ((segment, "text"),)
        for row, field in rows:
            start, end, text = row["start"], row["end"], row[field]
            if (not math.isfinite(start) or not math.isfinite(end)
                    or start < 0 or end < start or not isinstance(text, str)
                    or "\0" in text):
                raise ValueError("OpenCC returned invalid subtitle text or timestamps")
            yield round(start * 1000), round(end * 1000), text, speaker


def save_transcript(service, operation, media, transcript, translated=False):
    rows = transcript.get("segments")
    if not isinstance(rows, list) or not rows or len(rows) > 100_000:
        raise ValueError("The OpenCC result has no usable subtitle cues.")
    segments = []
    for start, end, text, speaker in subtitle_rows(transcript, word_level=False):
        if not text.strip() or not isinstance(speaker, str) or len(speaker) > 256:
            raise ValueError("The OpenCC result contains an invalid cue.")
        segments.append(Segment(start, end, text, speaker=speaker))
    language = transcript.get("language")
    language = language if isinstance(language, str) and language in LANGUAGES else None
    insert_opencc_result(service, operation, media, segments, language, translated and language == "en")


class DesktopReceiver(QObject):
    """Publish the live Buzz history window through OpenCC's existing desktop channel."""

    def __init__(self, window):
        super().__init__(window)
        self.window = window
        self.session = uuid4().hex
        self.directory = None
        self.last_refresh = 0.0
        self.timer = QTimer(self)
        self.timer.timeout.connect(self.poll)
        QApplication.instance().aboutToQuit.connect(self.close)
        self.timer.start(250)

    def create_directory(self):
        if sys.platform == "win32":
            base = os.environ.get("LOCALAPPDATA")
            if not base:
                return
            root = Path(base)
        elif sys.platform == "darwin":
            root = Path(os.environ.get("BUZZ_OPENCC_LOGIN_HOME") or Path.home()) / "Library" / "Application Support"
        else:
            return
        base = root / "OpenCC" / "DesktopDelivery" / "Buzz"
        base.mkdir(parents=True, exist_ok=True, mode=0o700)
        directory = base / f"desktop-{self.session}"
        directory.mkdir(mode=0o700)
        self.directory = directory

    def publish(self, name, record):
        target = self.directory / name
        pending = target.with_suffix(".part")
        with pending.open("w", encoding="utf-8") as output:
            json.dump(record, output, ensure_ascii=False)
        pending.replace(target)

    def close(self):
        self.timer.stop()
        directory, self.directory = self.directory, None
        if directory is None:
            return
        try:
            for path in directory.iterdir():
                if path.is_file():
                    path.unlink(missing_ok=True)
            directory.rmdir()
        except OSError:
            logging.warning("Could not remove the closed Buzz receiving window directory")

    def poll(self):
        try:
            if not self.window.isVisible():
                return
            if self.directory is None:
                self.create_directory()
                if self.directory is None:
                    return
            now = time.monotonic()
            if now - self.last_refresh >= 1.0:
                self.publish("receiver.json", {"session": self.session, "title": self.window.windowTitle()})
                self.last_refresh = now
            for path in islice(self.directory.glob("request-*.json"), 8):
                request_id = path.stem.removeprefix("request-")
                if not re.fullmatch(r"[0-9a-f]{32}", request_id):
                    continue
                try:
                    with path.open("rb") as stream:
                        raw = stream.read(MAX_FRAME + 1)
                    path.unlink()
                except FileNotFoundError:
                    continue
                loaded = False
                try:
                    if len(raw) > MAX_FRAME:
                        raise ValueError("OpenCC request is too large.")
                    self.apply(request_id, json.loads(raw))
                    loaded = True
                except Exception as error:
                    # Stock Buzz's DAO can raise a bare Exception on SQL errors.
                    logging.warning("Buzz could not accept the OpenCC result: %s", error)
                self.publish(f"receipt-{request_id}.json", {"id": request_id, "session": self.session, "loaded": loaded})
        except OSError:
            logging.exception("OpenCC desktop reception is unavailable")

    def apply(self, request_id, request):
        if request.get("id") != request_id or request.get("session") != self.session:
            raise SourceChanged("The Buzz receiving window changed.")
        expires = request.get("expires")
        if type(expires) is not int or expires <= time.time_ns() // 1_000_000:
            raise SourceChanged("The Buzz receiving request expired.")
        media = Path(request["media"])
        if not media.is_absolute():
            raise ValueError("Choose a local media file.")
        media = media.resolve(strict=True)
        OpenCCSession._stat_identity(media)
        transcript = request["transcript"]
        identity = transcript["inputIdentity"]
        if transcript.get("timeBase") != "source-media-absolute" and (
            transcript.get("timeBase") != "normalized-input-relative" or identity.get("clipStartMs") != 0
        ):
            raise ValueError("The OpenCC result does not use the source media time base.")
        operation = UUID(request["operation"])
        save_transcript(self.window.transcription_service, operation, media, transcript, request.get("outputTranslated") is True)
        self.window.table_widget.refresh_all()


"""Save an OpenCC result as one completed record in the stock Buzz database."""

from datetime import datetime

from buzz.db.entity.transcription import Transcription
from buzz.db.entity.transcription_segment import TranscriptionSegment
from buzz.model_loader import ModelType
from buzz.transcriber.transcriber import FileTranscriptionTask, Task


def insert_opencc_result(service, operation, media, segments, language, translate_to_english):
    """Use the original Buzz DAOs and commit the record and cues together."""
    key = str(operation)
    task = Task.TRANSLATE if translate_to_english else Task.TRANSCRIBE
    status = FileTranscriptionTask.Status.COMPLETED
    source = FileTranscriptionTask.Source.FILE_IMPORT
    # Stock 1.4.5 decodes its model field as a closed enum when showing history.
    model_type = ModelType.OPEN_AI_WHISPER_API.value
    name = f"{media.stem} [OpenCC]"
    cues = [(cue.start, cue.end, cue.text, cue.speaker or "") for cue in segments]
    dao = service.transcription_dao
    database = dao.db
    if not database.transaction():
        raise RuntimeError(database.lastError().text())
    try:
        record = dao.find_by_id(key)
        if record is None:
            now = datetime.now().isoformat()
            dao.insert(Transcription(
                id=key, file=str(media), name=name, model_type=model_type, task=task.value,
                status=status.value, source=source.value, language=language, time_queued=now,
                time_started=now, time_ended=now, progress=1.0,
                notes="Created locally with OpenCC.",
            ))
            for start, end, text, speaker in cues:
                service.transcription_segment_dao.insert(TranscriptionSegment(
                    transcription_id=key, start_time=start, end_time=end,
                    text=text, speaker=speaker, translation="",
                ))
        else:
            persisted = [(cue.start_time, cue.end_time, cue.text, cue.speaker or "")
                         for cue in service.get_transcription_segments(operation)]
            if ((record.name, record.file, record.model_type, record.status, record.task, record.language)
                    != (name, str(media), model_type, status.value, task.value, language) or persisted != cues):
                raise ValueError("The existing Buzz history result belongs to a different OpenCC operation")
        if not database.commit():
            raise RuntimeError(database.lastError().text())
    except Exception:
        database.rollback()
        raise


"""In-app OpenCC action loaded by the original Buzz 1.4.5 plugin manager."""

import hashlib
import json
from pathlib import Path

from PyQt6.QtCore import Qt, QTimer
from PyQt6.QtGui import QAction
from PyQt6.QtWidgets import QApplication, QMessageBox, QToolButton

from buzz.plugins.base import BuzzPlugin, PluginMetadata


def is_opencc_history(notes, name):
    return notes == "Created locally with OpenCC." and str(name).endswith(" [OpenCC]")


class OpenCCPlugin(BuzzPlugin):
    metadata = PluginMetadata(
        id="org.openstems.opencc",
        name="OpenCC",
        description="Transcribe or translate files with OpenCC and save subtitles to Buzz history.",
        version="1.1.0",
    )

    def __init__(self):
        from buzz.widgets import transcription_tasks_table_widget as history
        from PyQt6.QtSql import QSqlTableModel

        # Buzz loads plugins before building its history. Expose the same text
        # to assistive technology as the column delegate paints on the screen.
        if history.QSqlTableModel is QSqlTableModel:
            class HistoryModel(QSqlTableModel):
                def data(self, index, role=Qt.ItemDataRole.DisplayRole):
                    if index.isValid() and index.column() == history.Column.MODEL_TYPE.value and role == Qt.ItemDataRole.AccessibleTextRole:
                        notes = super().data(index.siblingAtColumn(history.Column.NOTES.value))
                        name = super().data(index.siblingAtColumn(history.Column.NAME.value))
                        if is_opencc_history(notes, name):
                            return "OpenCC"
                    return super().data(index, role)

            history.QSqlTableModel = HistoryModel
        QTimer.singleShot(0, self.register)

    def register(self):
        from buzz.widgets.main_window import MainWindow

        for window in QApplication.topLevelWidgets():
            if not isinstance(window, MainWindow) or window.findChild(QAction, self.metadata.id):
                continue
            # Buzz stores a closed model enum. Identify offline imports in its history
            # without changing the rendering of recordings made by Buzz itself.
            from buzz.widgets.record_delegate import RecordDelegate
            from buzz.widgets.transcription_tasks_table_widget import Column

            table = window.table_widget
            column = Column.MODEL_TYPE.value
            original_label = table.itemDelegateForColumn(column).callback
            def history_model(record, fallback=original_label):
                if is_opencc_history(record.value("notes"), record.value("name")):
                    return "OpenCC"
                return fallback(record)

            label_delegate = RecordDelegate(history_model)
            label_delegate.setParent(table)
            table.setItemDelegateForColumn(column, label_delegate)
            action = QAction("OpenCC", window)
            action.setObjectName(self.metadata.id)
            action.setToolTip("Open OpenCC subtitle processing")
            action.triggered.connect(lambda checked=False, host=window: self.open(host))
            button = QToolButton(window.toolbar)
            button.setToolButtonStyle(Qt.ToolButtonStyle.ToolButtonTextOnly)
            button.setDefaultAction(action)
            window.toolbar.addWidget(button)
            window._opencc_desktop_receiver = DesktopReceiver(window)

    def open(self, window):
        try:
            config = json.loads(Path(__file__).with_name("opencc-install.json").read_text(encoding="utf-8"))
            if config["schema"] != "OpenCC.StockBuzzPluginInstall/1":
                raise ValueError("Invalid OpenCC installation record")
            executable = Path(config["binary"])
            if not executable.is_absolute() or not executable.is_file():
                raise ValueError("The OpenCC application could not be found")
            with executable.open("rb") as application:
                if hashlib.file_digest(application, "sha256").hexdigest() != config["sha256"]:
                    raise ValueError("The OpenCC application differs from the installation record")
        except (KeyError, TypeError, ValueError, OSError) as error:
            QMessageBox.warning(window, "OpenCC", str(error))
            return
        session = getattr(window, "_opencc_plugin_window", None)
        if session is None:
            session = OpenCCWindow(window, executable)
            window._opencc_plugin_window = session
        session.open()

