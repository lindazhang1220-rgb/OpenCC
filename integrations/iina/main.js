const { core, event, file, menu, mpv, preferences, utils } = iina;
const executableKey = "openccExecutable";
const subtitlesKey = "openccSubtitleFiles";
let pending;
let lastMedia;

function mediaPath() {
  const path = mpv.getString("path");
  return typeof path === "string" && path.startsWith("/") && file.exists(path) ? path : null;
}

function availableResults() {
  try {
    const results = JSON.parse(preferences.get(subtitlesKey) || "{}");
    if (results && !Array.isArray(results) && typeof results === "object") return results;
  } catch {}
  return {};
}

function loadSubtitle(path) {
  mpv.command("sub-add", [path, "select", "OpenCC"]);
}

function rememberResult(media, subtitle) {
  const results = availableResults();
  delete results[media];
  results[media] = subtitle;
  const recent = Object.fromEntries(Object.entries(results).slice(-32));
  preferences.set(subtitlesKey, JSON.stringify(recent));
  preferences.sync();
}

function restoreSubtitle() {
  const media = mediaPath();
  const subtitle = media && availableResults()[media];
  if (media !== lastMedia && typeof subtitle === "string" && file.exists(subtitle)) {
    loadSubtitle(subtitle);
  }
  lastMedia = media;
}

async function advertiseDesktopReceiver() {
  const uuid = await utils.exec("/usr/bin/uuidgen", []);
  const session = uuid.stdout.trim().replace(/-/g, "").toLowerCase();
  if (uuid.status !== 0 || !/^[0-9a-f]{32}$/.test(session)) return;
  const directory = "@data/desktop-" + session;
  const diskDirectory = utils.resolvePath(directory);
  if (!diskDirectory) return;
  const created = await utils.exec("/bin/mkdir", ["-m", "700", diskDirectory]);
  if (created.status !== 0) return;
  const waitingForTrack = new Map();
  let opening;

  function finish(id, loaded) {
    file.write(directory + "/receipt-" + id + ".json", JSON.stringify({ session, id, loaded }));
  }

  setInterval(() => {
    const media = mediaPath();
    const idle = !mpv.getString("path") && !opening;
    file.write(directory + "/receiver.json", JSON.stringify({ session, media, opensMedia: idle }));
    if (opening) {
      if (media === opening.media) {
        if (Date.now() < opening.expires) {
          loadSubtitle(opening.subtitle);
          waitingForTrack.set(opening.id, opening);
        } else finish(opening.id, false);
        opening = undefined;
      } else if (media || Date.now() >= opening.expires) {
        finish(opening.id, false);
        opening = undefined;
      }
    }
    for (const [id, waiting] of waitingForTrack) {
      const tracks = mpv.getNative("track-list");
      const loaded = media === waiting.media && Array.isArray(tracks) && tracks.some(track =>
        track.type === "sub" && track.selected && track["external-filename"] === waiting.subtitle);
      if (!loaded && media === waiting.media && Date.now() < waiting.expires) continue;
      if (loaded) rememberResult(media, waiting.subtitle);
      finish(id, loaded);
      waitingForTrack.delete(id);
    }

    for (const entry of file.list(directory, { includeSubDir: false })) {
      const id = /^request-([a-f0-9]{32})\.json$/.exec(entry.filename)?.[1];
      if (!id || entry.isDir || waitingForTrack.has(id)) continue;
      const requestPath = directory + "/" + entry.filename;
      try {
        const request = JSON.parse(file.read(requestPath, {}));
        file.delete(requestPath);
        const openMedia = request.openMedia === true && idle && !opening && !mpv.getString("path") &&
          typeof request.media === "string" && request.media.startsWith("/") && file.exists(request.media);
        const sameMedia = media && request.media === media && mediaPath() === media;
        if (request.session !== session || request.id !== id || (!sameMedia && !openMedia) ||
          !Number.isSafeInteger(request.expires) || request.expires <= Date.now() ||
          typeof request.srt !== "string" || !request.srt) {
          finish(id, false);
          continue;
        }
        const subtitleName = "/result-" + id + ".srt";
        const subtitle = diskDirectory + subtitleName;
        file.write(directory + subtitleName, request.srt);
        if (openMedia) {
          opening = { id, media: request.media, subtitle, expires: request.expires };
          try { mpv.command("loadfile", [request.media, "replace"]); }
          catch (error) { opening = undefined; throw error; }
        } else {
          loadSubtitle(subtitle);
          waitingForTrack.set(id, { media, subtitle, expires: request.expires });
        }
      } catch {
        finish(id, false);
      }
    }
  }, 650);
}

function selectedAudioOrdinal() {
  const tracks = mpv.getNative("track-list");
  if (!Array.isArray(tracks)) return undefined;
  const audio = tracks.filter(track => track.type === "audio" && !track.external);
  if (!audio.length || audio.some(track => !Number.isInteger(track["ff-index"]))) return undefined;
  audio.sort((first, second) => first["ff-index"] - second["ff-index"]);
  if (new Set(audio.map(track => track["ff-index"])).size !== audio.length) return undefined;
  const selected = audio.findIndex(track => track.selected);
  return selected >= 0 && selected < 256 ? selected : undefined;
}

async function transcribe() {
  if (pending) {
    core.osd("An OpenCC window is already open for this player.");
    return;
  }
  const media = mediaPath();
  const managedLauncher = "@data/opencc-launcher.txt";
  const launcher = file.exists(managedLauncher) ? file.read(managedLauncher, {}) : preferences.get(executableKey);
  const executable = typeof launcher === "string" ? launcher.trim() : null;
  if (typeof executable !== "string" || !utils.fileInPath(executable)) {
    core.osd("Run OpenCC Setup to connect IINA.");
    return;
  }

  const job = {};
  pending = job;
  let timer;
  try {
    if (!media) {
      const exit = await utils.exec(executable, []);
      if (exit.status !== 0) throw Error("OpenCC could not start.");
      return;
    }
    const uuid = await utils.exec("/usr/bin/uuidgen", []);
    const sessionId = uuid.stdout.trim().replace(/-/g, "").toLowerCase();
    if (uuid.status !== 0 || !/^[0-9a-f]{32}$/.test(sessionId)) throw Error("Cannot create an OpenCC session.");
    const directory = utils.resolvePath("@data/" + sessionId);
    const created = await utils.exec("/bin/mkdir", ["-m", "700", directory]);
    if (created.status !== 0) throw Error("Cannot create the OpenCC output folder.");
    const request = directory + "/request.json";
    const result = directory + "/result.srt";
    const audioTrack = selectedAudioOrdinal();
    file.write(request, JSON.stringify({ host: "IINA", sessionId, mediaPath: media, audioTrack }));
    if (mediaPath() !== media) throw Error("The local media changed before OpenCC opened.");

    function acceptResult() {
      if (job.saved || !file.exists(result)) return;
      job.saved = true;
      rememberResult(media, result);
      if (mediaPath() === media) {
        loadSubtitle(result);
        core.osd("OpenCC subtitles loaded.");
      } else {
        core.osd("OpenCC subtitles saved for the earlier file.");
      }
    }
    timer = setInterval(acceptResult, 500);
    const exit = await utils.exec(executable, ["--file-host-request", request]);
    acceptResult();
    if (!job.saved && exit.status !== 0) throw Error("OpenCC could not start.");
  } catch (error) {
    core.osd(String(error));
  } finally {
    if (timer !== undefined) clearInterval(timer);
    pending = undefined;
  }
}

menu.addItem(menu.item("OpenCC", () => void transcribe()));
event.on("iina.file-loaded", () => {
  lastMedia = null;
  restoreSubtitle();
});
restoreSubtitle();
void advertiseDesktopReceiver().catch(() => {});
