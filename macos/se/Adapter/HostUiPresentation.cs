using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Text.Json.Serialization;

namespace OpenCC.SE.Adapter;

// Presentation only: never part of document identity, processing language or
// model requests. Read the already-loaded SE translation; do not load/change it.
public sealed record HostUiPresentation([property:JsonPropertyName("uiLocale")]string? UiLocale,[property:JsonPropertyName("configuredLanguage")]string? ConfiguredLanguage,[property:JsonPropertyName("source")]string Source,[property:JsonPropertyName("resolution")]string Resolution)
{
    private static readonly Regex LocaleSyntax=new("^[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*$",RegexOptions.CultureInvariant);
    internal static HostUiPresentation Read(object viewModel)
    {
        string? configured=null;
        try
        {
            var se=ReflectionAccess.HostType(viewModel,"Nikse.SubtitleEdit.Logic.Config.Se");
            var settings=se.GetProperty("Settings",BindingFlags.Public|BindingFlags.Static)?.GetValue(null);
            var general=settings is null?null:ReflectionAccess.Get(settings,"General");
            configured=general is null?null:ReflectionAccess.Get(general,"Language") as string;
            var loaded=se.GetProperty("Language",BindingFlags.Public|BindingFlags.Static)?.GetValue(null);
            var locale=NormalizeLocale(loaded is null?null:ReflectionAccess.Get(loaded,"CultureName") as string);
            return new(locale,configured,"subtitle-edit",locale is null?"unresolved":"native-culture");
        }
        // Optional display metadata must not break a guarded subtitle operation.
        catch(Exception){return new(null,configured,"subtitle-edit","unresolved");}
    }
    internal static string? NormalizeLocale(string? value)
    {
        var locale=value?.Trim();
        if(string.IsNullOrEmpty(locale)||locale.Length>85||!LocaleSyntax.IsMatch(locale))return null;
        // The original SE Japanese language resource declares this legacy typo.
        if(locale.Equals("jp-JP",StringComparison.OrdinalIgnoreCase))locale="ja-JP";
        try{return CultureInfo.GetCultureInfo(locale).Name is {Length:>0} name?name:null;}
        catch(CultureNotFoundException){return null;}
    }
}
