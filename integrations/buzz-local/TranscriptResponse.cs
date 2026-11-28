using System.Text.Json;

internal static class TranscriptResponse
{
    internal static object FromOpenCc(JsonElement transcript, bool wordTiming, bool translate)
    {
        var segments = new List<object>();
        var allWords = new List<object>();
        var texts = new List<string>();
        var end = 0d;
        foreach (var segment in transcript.GetProperty("segments").EnumerateArray())
        {
            (double start, double stop) = Times(segment);
            var text = segment.GetProperty("text").GetString();
            if (string.IsNullOrWhiteSpace(text))
                continue;
            var words = new List<object>();
            if (segment.TryGetProperty("words", out var timings) && timings.ValueKind == JsonValueKind.Array)
                foreach (var timing in timings.EnumerateArray())
                {
                    (double beginWord, double endWord) = Times(timing);
                    var word = timing.GetProperty("word").GetString();
                    if (!string.IsNullOrWhiteSpace(word))
                        words.Add(new { word, start = beginWord, end = endWord });
                }
            if (wordTiming && words.Count == 0)
                throw new InvalidDataException("The configured OpenCC model has no word timestamps for this result. Turn off word-level timing in Buzz.");
            allWords.AddRange(words);
            segments.Add(new { id = segments.Count, start, end = stop, text, words });
            texts.Add(text);
            end = Math.Max(end, stop);
        }
        if (segments.Count == 0)
            throw new InvalidDataException("OpenCC did not find any subtitles in the selected media.");
        return new
        {
            task = translate ? "translate" : "transcribe",
            language = transcript.GetProperty("language").GetString() ?? "und",
            duration = end, text = string.Join(" ", texts), segments, words = allWords
        };
    }

    private static (double Start, double Stop) Times(JsonElement value)
    {
        var start = value.GetProperty("start").GetDouble();
        var stop = value.GetProperty("end").GetDouble();
        if (!double.IsFinite(start) || !double.IsFinite(stop) || start < 0 || stop < start)
            throw new InvalidDataException("OpenCC returned an invalid subtitle time range.");
        return (start, stop);
    }
}
