using System.Text.Json;

namespace OpenCC.WorkerClient;

internal sealed class BoundedPipeReader(Stream pipe)
{
    private readonly byte[] _buffer = new byte[8192];
    private int _start;
    private int _end;

    public async Task<JsonDocument> ReadAsync(CancellationToken cancellationToken)
    {
        using var frame = new MemoryStream();
        while (true)
        {
            if (_start == _end)
            {
                _start = 0;
                _end = await pipe.ReadAsync(_buffer, cancellationToken).ConfigureAwait(false);
                if (_end == 0) throw new EndOfStreamException("Worker disconnected before a complete frame");
            }
            var newline = Array.IndexOf(_buffer, (byte)'\n', _start, _end - _start);
            var count = newline < 0 ? _end - _start : newline - _start + 1;
            if (frame.Length + count > Wire.MaxFrameBytes) throw new InvalidDataException("Worker frame exceeds size limit");
            frame.Write(_buffer, _start, count);
            _start += count;
            if (newline < 0) continue;
            return JsonDocument.Parse(frame.GetBuffer().AsMemory(0, checked((int)frame.Length)),
                new JsonDocumentOptions { MaxDepth = 64 });
        }
    }
}
