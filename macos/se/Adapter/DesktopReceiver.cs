using System.Globalization;
using System.Security.Cryptography;
using System.Text.Json;

namespace OpenCC.SE.Adapter;

internal static class DesktopReceiver
{
    private const int MaxRequest = 8 * 1024 * 1024;

    internal static void Attach(SeSession session)
    {
        if (!OperatingSystem.IsWindows() && !OperatingSystem.IsMacOS()) return;
        if (Environment.GetCommandLineArgs().Any(arg =>
            arg.StartsWith("--opencc-target-read:", StringComparison.Ordinal) ||
            arg.StartsWith("--opencc-target-socket:", StringComparison.Ordinal))) return;

        var userHome = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
        var appData = OperatingSystem.IsWindows()
            ? Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData)
            : string.IsNullOrEmpty(userHome) ? string.Empty : Path.Combine(userHome, "Library", "Application Support");
        if (string.IsNullOrEmpty(appData)) return;

        var directory = Path.Combine(appData, "OpenCC", "DesktopDelivery", "Subtitle Edit", "desktop-" + session.SessionId);
        var dispatcher = new AvaloniaUiDispatcher();
        IndependentTargetStartup.AfterLoaded(session, () =>
        {
            var cancellation = new CancellationTokenSource();
            void Cancel()
            {
                try { cancellation.Cancel(); }
                catch (ObjectDisposedException) { }
            }
            session.Disposed += Cancel;
            _ = Task.Run(async () =>
            {
                try { await RunAsync(session, dispatcher, directory, cancellation.Token).ConfigureAwait(false); }
                finally
                {
                    session.Disposed -= Cancel;
                    cancellation.Dispose();
                }
            });
        }, () => { });
    }

    private static SeContext? Capture(SeSession session)
    {
        try
        {
            var window = ReflectionAccess.Required(session.ViewModel, "Window");
            if (ReflectionAccess.Get(window, "IsVisible") is not true ||
                ReflectionAccess.Get(window, "IsEnabled") is false) return null;
            var context = session.ReadContext();
            var media = context.MediaPath;
            return context.CanCreateNew && context.CanCreateCurrentDocument &&
                (CanOpenMedia(session, context) || media is not null && Path.IsPathFullyQualified(media) && File.Exists(media))
                ? context : null;
        }
        catch (Exception error) when (error is InvalidOperationException or NotSupportedException or System.Reflection.TargetInvocationException)
        {
            // The host can temporarily detach its editor while opening a document.
            return null;
        }
    }

    private static bool CanOpenMedia(SeSession session, SeContext context) =>
        string.IsNullOrEmpty(context.MediaPath) && session.EmptyTargetIsSafe(context);

    internal static string Revision(SeContext context) =>
        context.DocumentGeneration.ToString(CultureInfo.InvariantCulture) + "-" + context.DocumentRevision;

    private static async Task RunAsync(SeSession session, IHostUiDispatcher dispatcher, string directory, CancellationToken token)
    {
        var registration = Path.Combine(directory, "receiver.json");
        var publishedAt = DateTimeOffset.MinValue;
        try
        {
            Directory.CreateDirectory(directory);
            using var timer = new PeriodicTimer(TimeSpan.FromMilliseconds(250));
            do
            {
                token.ThrowIfCancellationRequested();
                if (DateTimeOffset.UtcNow - publishedAt >= TimeSpan.FromSeconds(1))
                {
                    var state = await dispatcher.InvokeAsync(() =>
                    {
                        var context = Capture(session);
                        var window = ReflectionAccess.Required(session.ViewModel, "Window");
                        return (Context: context, Title: ReflectionAccess.Get(window, "Title") as string);
                    }, token).ConfigureAwait(false);
                    if (state.Context is { } context)
                        Publish(registration, new { session = session.SessionId, media = context.MediaPath,
                            opensMedia = string.IsNullOrEmpty(context.MediaPath), title = state.Title, revision = Revision(context) });
                    else File.Delete(registration);
                    publishedAt = DateTimeOffset.UtcNow;
                }
                foreach (var request in Directory.EnumerateFiles(directory, "request-*.json").Take(8))
                    await HandleAsync(session, dispatcher, request, token).ConfigureAwait(false);
            } while (await timer.WaitForNextTickAsync(token).ConfigureAwait(false));
        }
        catch (OperationCanceledException) when (token.IsCancellationRequested) { }
        catch (Exception error) { System.Diagnostics.Debug.WriteLine("OpenCC desktop receiver: " + error.Message); }
        finally
        {
            try
            {
                if (Directory.Exists(directory))
                {
                    foreach (var file in Directory.EnumerateFiles(directory)) File.Delete(file);
                    Directory.Delete(directory);
                }
            }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
    }

    private static void Publish<T>(string path, T value)
    {
        var pending = Path.ChangeExtension(path, ".part");
        File.WriteAllBytes(pending, JsonSerializer.SerializeToUtf8Bytes(value));
        File.Move(pending, path, overwrite: true);
    }

    private static async Task HandleAsync(SeSession session, IHostUiDispatcher dispatcher, string path, CancellationToken token)
    {
        var id = Path.GetFileNameWithoutExtension(path)["request-".Length..];
        if (id.Length != 32 || !id.All(char.IsAsciiHexDigit)) return;

        bool loaded = false;
        string? message = null;
        try
        {
            byte[] bytes;
            await using (var input = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read | FileShare.Delete, 81920, true))
            {
                if (input.Length is <= 0 or > MaxRequest) throw new InvalidDataException("The result exceeds the Subtitle Edit transfer limit.");
                bytes = new byte[input.Length];
                await input.ReadExactlyAsync(bytes, token).ConfigureAwait(false);
            }
            File.Delete(path);
            using var document = JsonDocument.Parse(bytes);
            var envelope = document.RootElement;
            if (envelope.GetProperty("id").GetString() != id || envelope.GetProperty("session").GetString() != session.SessionId)
                throw new HostConflictException("The selected Subtitle Edit window changed.");
            var expires = envelope.GetProperty("expires").GetInt64();
            RequireLive(expires);
            var revision = envelope.GetProperty("revision").GetString();
            var media = envelope.GetProperty("media").GetString();
            var openMedia = envelope.TryGetProperty("openMedia", out var open) && open.ValueKind == JsonValueKind.True;
            var snapshot = await dispatcher.InvokeAsync(() => Match(session, revision, media, openMedia), token).ConfigureAwait(false);
            var sourceHash = envelope.GetProperty("sourceSha256").GetString();
            if (sourceHash is null || sourceHash.Length != 64 || !sourceHash.All(char.IsAsciiHexDigit))
                throw new InvalidDataException("OpenCC did not provide a valid media identity.");
            using var deadline = CancellationTokenSource.CreateLinkedTokenSource(token);
            deadline.CancelAfter(TimeSpan.FromMilliseconds(Math.Clamp(expires - DateTimeOffset.UtcNow.ToUnixTimeMilliseconds(), 1, 45_000)));
            if (media is null || !Path.IsPathFullyQualified(media)) throw new InvalidDataException("OpenCC did not provide local media.");
            await using var source = new FileStream(media, FileMode.Open, FileAccess.Read, FileShare.Read, 81920, true);
            var stamp = MediaStamp(media);
            var actual = Convert.ToHexStringLower(await SHA256.HashDataAsync(source, deadline.Token).ConfigureAwait(false));
            if (!StringComparer.OrdinalIgnoreCase.Equals(sourceHash, actual))
                throw new HostConflictException("The source media changed after OpenCC generated the subtitles.");
            if (openMedia)
            {
                RequireLive(expires);
                var operation = Guid.NewGuid().ToString("N");
                var prepare = new CurrentMediaRequest(operation, snapshot.DocumentId, snapshot.DocumentRevision,
                    media, null, id);
                var ready = await CurrentMediaPreparation.RunAsync(session, snapshot, prepare, dispatcher,
                    new SharedPrototypeCodec(), deadline.Token).ConfigureAwait(false);
                if (!ready.Ready || ready.AfterRevision is null)
                    throw new HostConflictException(ready.Message ?? "Subtitle Edit could not open the selected media.");
                snapshot = await dispatcher.InvokeAsync(() =>
                {
                    var after = Capture(session);
                    if (after is null || after.DocumentId != ready.AfterDocumentId ||
                        after.DocumentRevision != ready.AfterRevision ||
                        !CurrentMediaPreparation.SamePath(after.MediaPath, media))
                        throw new HostConflictException("The Subtitle Edit document changed after opening media.");
                    return after;
                }, deadline.Token).ConfigureAwait(false);
                revision = Revision(snapshot);
            }
            var command = SharedPrototypeCodec.DecodeDesktopTranscript(envelope.GetProperty("transcript"), snapshot, actual, id);
            var receipt = await dispatcher.InvokeAsync(() =>
            {
                RequireLive(expires);
                Match(session, revision, media);
                if (MediaStamp(snapshot.MediaPath!) != stamp)
                    throw new HostConflictException("The source media changed while the result was being sent.");
                return session.Apply(snapshot, command);
            }, deadline.Token).ConfigureAwait(false);
            loaded = receipt.Status == "applied";
            message = receipt.Message;
        }
        catch (FileNotFoundException) when (!token.IsCancellationRequested)
        {
            message = "Subtitle Edit could not open the transfer or the selected media.";
        }
        catch (OperationCanceledException) when (!token.IsCancellationRequested)
        {
            message = "The transfer expired before Subtitle Edit could confirm it.";
        }
        catch (Exception error) when (error is not OperationCanceledException)
        {
            message = error.Message;
        }
        finally { File.Delete(path); }

        token.ThrowIfCancellationRequested();
        Publish(Path.Combine(Path.GetDirectoryName(path)!, $"receipt-{id}.json"), new { id, session = session.SessionId, loaded, message });
    }

    private static void RequireLive(long expires)
    {
        if (expires <= DateTimeOffset.UtcNow.ToUnixTimeMilliseconds())
            throw new HostConflictException("The transfer to Subtitle Edit expired.");
    }

    private static SeContext Match(SeSession session, string? revision, string? media, bool openMedia = false)
    {
        var context = Capture(session);
        if (context is null || Revision(context) != revision ||
            !(openMedia ? CanOpenMedia(session, context) : CurrentMediaPreparation.SamePath(context.MediaPath, media)))
            throw new HostConflictException("The selected Subtitle Edit document or media changed.");
        return context;
    }

    private static (long Length, DateTime Modified, DateTime Created) MediaStamp(string path)
    {
        var info = new FileInfo(path);
        return (info.Length, info.LastWriteTimeUtc, info.CreationTimeUtc);
    }
}
