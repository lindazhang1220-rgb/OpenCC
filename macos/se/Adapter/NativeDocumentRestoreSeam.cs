using System.Reflection;

namespace OpenCC.SE.Adapter;

// Exact observed native field layouts. 5.1 posts an index only; 5.2+ also
// carries a row reference. Cancelling the payload lets the native callback
// execute its existing negative-index exit/finally, including anchor disposal.
internal static class NativeDocumentRestoreSeam
{
    private const BindingFlags Fields=BindingFlags.Instance|BindingFlags.NonPublic|BindingFlags.DeclaredOnly;
    private static readonly Guid Windows51=Guid.Parse("520bccee-8ae0-4048-8c70-edcdccdcdf91");
    private static readonly Guid Mac51=Guid.Parse("b9ac1843-b2e0-4ef7-b256-25570497684f");
    private sealed record Layout(FieldInfo Gate,FieldInfo PendingIndex,FieldInfo? PendingItem,FieldInfo FormatIntent);

    internal static bool IsSupported(object vm)=>TryLayout(vm.GetType(),out _);
    internal static bool UsesLegacyRowBoundEditors(object vm)
    {
        var type = vm.GetType();
        var mvid = type.Assembly.ManifestModule.ModuleVersionId;
        return type.FullName == "Nikse.SubtitleEdit.Features.Main.MainViewModel" &&
            (mvid == Windows51 || mvid == Mac51);
    }
    private static bool TryLayout(Type type,out Layout? layout)
    {
        layout=null;
        var mvid=type.Assembly.ManifestModule.ModuleVersionId;
        if(type.FullName!="Nikse.SubtitleEdit.Features.Main.MainViewModel"||!SeSession.KnownAutoApplyHost(mvid))return false;
        FieldInfo? Typed(string name,Type expected)
        {
            var field=type.GetField(name,Fields);return field?.FieldType==expected?field:null;
        }
        var gate=Typed("_scrollLock",typeof(System.Threading.Lock));
        var index=Typed("_pendingScrollIndex",typeof(int));
        var intent=Typed("_formatChangedByUser",typeof(bool));
        if(gate is null||index is null||intent is null||Typed("_shiftSelectAnchorIndex",typeof(int)) is null||Typed("_shiftSelectCurrentIndex",typeof(int)) is null)return false;
        var item=type.GetField("_pendingScrollItem",Fields);
        if(mvid==Windows51||mvid==Mac51)
        {if(item is not null)return false;}
        else if(item?.FieldType.FullName!="Nikse.SubtitleEdit.Features.Main.SubtitleLineViewModel")return false;
        layout=new(gate,index,item,intent);return true;
    }
    internal static bool CancelPendingSelection(object vm)
    {
        if(!TryLayout(vm.GetType(),out var fields))return false;
        var gate=fields!.Gate.GetValue(vm) as System.Threading.Lock??throw new InvalidOperationException("Native selection lock unavailable");
        lock(gate)
        {
            fields.PendingIndex.SetValue(vm,-1);
            fields.PendingItem?.SetValue(vm,null);
        }
        return true;
    }
    internal static void RetainCurrentFormat(object vm)
    {
        if(!TryLayout(vm.GetType(),out var fields))throw new NotSupportedException("Native document format-intent layout unavailable");
        fields!.FormatIntent.SetValue(vm,true);
    }
}
