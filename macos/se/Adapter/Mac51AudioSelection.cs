using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;

namespace OpenCC.SE.Adapter;

// The verified Mac 5.1 host reads the FLAG /selected into a Double& buffer.
// Read the same live flag as STRING through its existing, correctly typed
// native delegate instead. No library load, player mutation, or aid inference.
internal static class Mac51AudioSelection
{
    private static readonly Guid HostMvid=new("b9ac1843-b2e0-4ef7-b256-25570497684f");
    internal static bool Supports(Type player)=>player.FullName=="Nikse.SubtitleEdit.Logic.VideoPlayers.LibMpvDynamic.LibMpvDynamicPlayer"&&player.Module.ModuleVersionId==HostMvid;

    internal static bool IsSelected(object player,object[] tracks,int nativeId,int streamIndex)
    {
        if(!Supports(player.GetType())||ReflectionAccess.Get(player,"_mpv") is not IntPtr handle||handle==IntPtr.Zero||
           ReflectionAccess.Get(player,"_mpvGetPropertyString") is not Delegate get||ReflectionAccess.Get(player,"_mpvFree") is not Delegate free)return false;
        var catalog=new List<(int Id,int Stream)>();
        foreach(var track in tracks)
        {
            if(ReflectionAccess.Get(track,"Id") is not int id||id<0||ReflectionAccess.Get(track,"FfIndex") is not int stream||stream<0)return false;
            catalog.Add((id,stream));
        }
        return Confirms(name=>ReadProperty(get,free,handle,name),catalog.ToArray(),nativeId,streamIndex);
    }

    internal static bool Confirms(Func<string,string?> read,(int Id,int Stream)[] expected,int nativeId,int streamIndex)
    {
        if(expected.Length==0||expected.Distinct().Count()!=expected.Length||expected.Select(t=>t.Id).Distinct().Count()!=expected.Length||
           expected.Select(t=>t.Stream).Distinct().Count()!=expected.Length||!expected.Contains((nativeId,streamIndex)))return false;
        var countText=read("track-list/count");
        if(!Number(countText,out var count)||count is <1 or >4096)return false;
        var audio=new List<(int Id,int Stream)>();var selected=new List<(int Id,int Stream)>();
        for(var i=0;i<count;i++)
        {
            var prefix="track-list/"+i.ToString(CultureInfo.InvariantCulture)+"/";
            var type=read(prefix+"type");if(string.IsNullOrEmpty(type))return false;
            if(type!="audio")continue;
            if(!Number(read(prefix+"id"),out var id)||!Number(read(prefix+"ff-index"),out var stream))return false;
            var flag=read(prefix+"selected");if(flag is not ("yes" or "no"))return false;
            audio.Add((id,stream));if(flag=="yes")selected.Add((id,stream));
        }
        // Verify every audio entry against the fresh native catalog. Extra,
        // absent, duplicate, changing, or unreadable tracks fail closed.
        return read("track-list/count")==countText&&audio.Count==expected.Length&&audio.Distinct().Count()==audio.Count&&
            audio.All(expected.Contains)&&selected.Count==1&&selected[0]==(nativeId,streamIndex);
    }

    private static bool Number(string? text,out int value)=>int.TryParse(text,NumberStyles.None,CultureInfo.InvariantCulture,out value);

    internal static string? ReadProperty(Delegate get,Delegate free,IntPtr handle,string name)
    {
        object?[] arguments=[handle,Encoding.UTF8.GetBytes(name+'\0'),1,IntPtr.Zero];
        try
        {
            return get.DynamicInvoke(arguments) is int result&&result>=0&&arguments[3] is IntPtr pointer&&pointer!=IntPtr.Zero
                ?Marshal.PtrToStringUTF8(pointer):null;
        }
        finally
        {
            if(arguments[3] is IntPtr pointer&&pointer!=IntPtr.Zero)free.DynamicInvoke(pointer);
        }
    }
}
