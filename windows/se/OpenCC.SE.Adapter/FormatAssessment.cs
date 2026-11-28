using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;

// Conservative facts for a specific observed host format and document. Null
// means unknown; it must never be treated as supported or absent by the UI.
internal static class FormatAssessment
{
    internal static (string SpeakerLabels,string Styles) Capabilities(string? typeName)
        =>typeName switch
        {
            "Nikse.SubtitleEdit.Core.SubtitleFormats.SubRip" => ("unsupported","unsupported"),
            "Nikse.SubtitleEdit.Core.SubtitleFormats.AdvancedSubStationAlpha" or
            "Nikse.SubtitleEdit.Core.SubtitleFormats.SubStationAlpha" => ("supported","supported"),
            _ => ("unknown","unknown")
        };

    internal static (bool? SpeakerLabels,bool? Styles) Presence(IReadOnlyList<SeCue> cues,string? header)
    {
        var rows=cues.Where(c=>!c.IsReferenceOnly).Select(c=>c.Paragraph).ToArray();
        bool? speaker=rows.All(r=>r.TryGetPropertyValue("actor",out var actor)&&(actor is null||actor is JsonValue value&&value.TryGetValue<string>(out _)))?false:null;
        if(rows.Any(r=>StringValue(r,"actor") is {Length:>0} actor&&!string.IsNullOrWhiteSpace(actor)))speaker=true;
        // A non-default style name or an ASS style table proves presence. In
        // all other cases richer inline/format-specific styling may still exist.
        bool? styles=rows.Any(r=>StringValue(r,"style") is {Length:>0} style&&!string.IsNullOrWhiteSpace(style)&&!style.Equals("Default",StringComparison.OrdinalIgnoreCase))||
            header?.Contains("[V4+ Styles]",StringComparison.OrdinalIgnoreCase)==true||header?.Contains("[V4 Styles]",StringComparison.OrdinalIgnoreCase)==true?true:null;
        return(speaker,styles);
    }
    private static string? StringValue(JsonObject row,string key)
        =>row[key] is JsonValue value&&value.TryGetValue<string>(out var text)?text:null;
}
