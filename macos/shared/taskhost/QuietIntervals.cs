using System.Buffers.Binary;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace OpenCC.Plugin.TaskHost;

// Some native ASR clocks end a word at the next token, including a long quiet gap.
// Tighten only edges inside sustained near-digital silence in the normalized PCM.
internal sealed class QuietIntervals
{
    private readonly List<(double Start, double End)> _gaps = [];
    private const int SampleRate = 16000;
    private const int QuietPeak = 16;

    public static QuietIntervals? TryRead(string wav, CancellationToken cancel)
    {
        try { return Read(wav, cancel); }
        catch (IOException) { return null; }
        catch (UnauthorizedAccessException) { return null; }
    }

    private static QuietIntervals Read(string wav, CancellationToken cancel)
    {
        var result = new QuietIntervals();
        using var file = File.OpenRead(wav);
        using var reader = new BinaryReader(file);
        if (file.Length < 12 || reader.ReadUInt32() != 0x46464952) return result;
        file.Position = 8;
        if (reader.ReadUInt32() != 0x45564157) return result;
        bool pcm = false;
        while (file.Position <= file.Length - 8)
        {
            uint id = reader.ReadUInt32(), length = reader.ReadUInt32();
            long next = file.Position + length;
            if (next > file.Length) return result;
            if (id == 0x20746D66 && length >= 16)
            {
                pcm = reader.ReadUInt16() == 1 && reader.ReadUInt16() == 1 && reader.ReadUInt32() == SampleRate;
                if (pcm) { file.Position += 6; pcm = reader.ReadUInt16() == 16; }
            }
            else if (id == 0x61746164 && pcm)
            {
                result.Scan(file, length, cancel);
                break;
            }
            file.Position = next + (length & 1);
        }
        return result;
    }

    private void Scan(Stream file, long bytes, CancellationToken cancel)
    {
        var buffer = new byte[64 * 1024];
        long sample = 0, quietStart = 0;
        while (bytes > 1)
        {
            cancel.ThrowIfCancellationRequested();
            int count = (int)Math.Min(bytes & ~1L, buffer.Length);
            file.ReadExactly(buffer.AsSpan(0, count));
            for (int offset = 0; offset < count; offset += 2, sample++)
            {
                int value = BinaryPrimitives.ReadInt16LittleEndian(buffer.AsSpan(offset, 2));
                if (value >= -QuietPeak && value <= QuietPeak) continue;
                AddGap(quietStart, sample);
                quietStart = sample + 1;
            }
            bytes -= count;
        }
        AddGap(quietStart, sample);
    }

    private void AddGap(long first, long last)
    {
        if (last - first >= SampleRate / 10)
            _gaps.Add(((double)first / SampleRate, (double)last / SampleRate));
    }

    private double Edge(double time, bool start, double? previousCueEnd = null)
    {
        int lo = 0, hi = _gaps.Count;
        while (lo < hi)
        {
            int mid = lo + (hi - lo) / 2;
            if (_gaps[mid].End < time) lo = mid + 1; else hi = mid;
        }
        // A model may put the first token just after the waveform has already resumed.
        // Use that onset only for the cue following a clear pause, without crossing another cue.
        if (start && previousCueEnd.HasValue && lo > 0)
        {
            var previous = _gaps[lo - 1];
            if (previous.End - previous.Start >= .40 && time - previous.End <= .15 &&
                previous.End >= previousCueEnd.Value)
                return previous.End;
        }
        // SRT rounds to milliseconds. A rounded end can land just beyond the quiet interval.
        if (!start && lo > 0 && time - _gaps[lo - 1].End <= .001)
            return _gaps[lo - 1].Start + .04;
        if (lo == _gaps.Count || _gaps[lo].Start > time) return time;
        var gap = _gaps[lo];
        return start && gap.End - time >= .10 ? gap.End - .04 :
               !start && time - gap.Start >= .10 ? gap.Start + .04 : time;
    }

    private void Tighten(JsonArray? segments)
    {
        if (segments == null) return;
        double previousEnd = 0;
        foreach (var node in segments.OfType<JsonObject>())
        {
            double start = node["start"]!.GetValue<double>(), end = node["end"]!.GetValue<double>();
            double from = Edge(start, true, previousEnd), to = Edge(end, false);
            previousEnd = from < to ? to : end;
            if (from >= to) continue;
            node["start"] = from; node["end"] = to;
            if (node["words"] is not JsonArray words) continue;
            foreach (var word in words.OfType<JsonObject>())
            {
                if (word["start"] is not JsonValue ws || word["end"] is not JsonValue we) continue;
                double first = Math.Clamp(ws.GetValue<double>(), from, to), last = Math.Clamp(we.GetValue<double>(), from, to);
                double a = first == start ? from : Edge(first, true);
                double b = Edge(last, false);
                word["start"] = a < b ? a : first; word["end"] = a < b ? b : last;
            }
        }
    }

    public JsonElement Apply(JsonElement input)
    {
        if (_gaps.Count == 0) return input;
        var data = JsonNode.Parse(input.GetRawText())!.AsObject();
        Tighten(data["formattedSegments"] as JsonArray);
        Tighten((data["source"] ?? data)["rawSegments"] as JsonArray);
        return JsonSerializer.SerializeToElement(data);
    }
}