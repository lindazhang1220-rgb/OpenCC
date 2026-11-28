using System.Collections;
using System.Reflection;

namespace OpenCC.SE.Adapter;

// Selection handlers update this independent label, but also move selection,
// trim editor text and reset caret/play-selection state. Refresh only the
// summary after our protected bulk apply or completed native history restore.
internal static class NativeStatusSummary
{
    internal static void Refresh(object vm)
    {
        var property=vm.GetType().GetProperty("StatusTextRight",BindingFlags.Instance|BindingFlags.Public|BindingFlags.NonPublic);
        if(property?.CanWrite!=true||property.PropertyType!=typeof(string))return;
        var rows=((IEnumerable)ReflectionAccess.Required(vm,"Subtitles")).Cast<object>().ToArray();
        var grid=ReflectionAccess.Get(vm,"SubtitleGrid");
        var selected=(grid is null?null:ReflectionAccess.Get(grid,"SelectedItems")) as IEnumerable??
            ReflectionAccess.Get(vm,"SubtitleGridSelectedItemsWithReference") as IEnumerable;
        var selection=selected?.Cast<object>().ToArray()??[];
        var template=string.Empty;
        if(selection.Length>1)
        {
            var se=vm.GetType().Assembly.GetType("Nikse.SubtitleEdit.Logic.Config.Se",false);
            if(se is null)return;
            var language=se.GetProperty("Language",BindingFlags.Static|BindingFlags.Public)?.GetValue(null)
                ??throw new InvalidOperationException("Native status language unavailable");
            template=ReflectionAccess.Required(ReflectionAccess.Required(language,"Main"),"XLinesSelectedOfY").ToString()!;
        }
        property.SetValue(vm,Format(rows,selection,template));
    }
    internal static string Format(IReadOnlyList<object> rows,IReadOnlyList<object> selected,string multiTemplate)
    {
        // Native 5.1-5.4 count the raw selection, including reference rows.
        if(selected.Count>1)return string.Format(multiTemplate,selected.Count,rows.Count);
        var row=selected.FirstOrDefault();
        if(row is null)return string.Empty;
        var index=-1;
        for(var i=0;i<rows.Count;i++)if(ReferenceEquals(rows[i],row)){index=i;break;}
        return $"{index+1:N0}/{rows.Count:N0}";
    }
}
