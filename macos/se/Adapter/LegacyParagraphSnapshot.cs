using System.Globalization;
using System.Reflection;
using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;

// 5.1/5.2 have native Paragraph but no PluginParagraph projection. This is a
// read-only, bounded projection; it is not yet a legacy apply/undo adapter.
internal static class LegacyParagraphSnapshot
{
    private static readonly (string Host,string Wire)[] Fields=[("Style","style"),("Actor","actor"),("Language","language"),
        ("Region","region"),("Effect","effect"),("Extra","extra"),("MarginL","marginL"),("MarginR","marginR"),
        ("MarginV","marginV"),("Layer","layer"),("IsComment","isComment"),("Forced","forced"),("NewSection","newSection"),("Bookmark","bookmark")];
    internal static JsonObject Project(object paragraph)
    {
        var start=Convert.ToDouble(ReflectionAccess.Required(ReflectionAccess.Required(paragraph,"StartTime"),"TotalMilliseconds"),CultureInfo.InvariantCulture);
        var end=Convert.ToDouble(ReflectionAccess.Required(ReflectionAccess.Required(paragraph,"EndTime"),"TotalMilliseconds"),CultureInfo.InvariantCulture);
        if(!double.IsFinite(start)||!double.IsFinite(end))throw new InvalidDataException("Host subtitle time is not finite");
        var text=ReflectionAccess.Get(paragraph,"Text");if(text is not null and not string)throw new InvalidDataException("Host subtitle text is not a string");
        var result=new JsonObject{["startMs"]=start,["endMs"]=end,["text"]=(string?)text??string.Empty};
        foreach(var (host,wire) in Fields)
        {
            var prop=paragraph.GetType().GetProperty(host,BindingFlags.Instance|BindingFlags.Public);
            if(prop is null)continue;var value=prop.GetValue(paragraph);
            result[wire]=value switch {null=>null,string s=>JsonValue.Create(s),bool b=>JsonValue.Create(b),int n=>JsonValue.Create(n),
                _=>throw new InvalidDataException("Unsupported host subtitle metadata: "+host)};
        }
        return result;
    }
}
