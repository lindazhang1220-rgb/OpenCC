using System.Collections;

namespace OpenCC.SE.Adapter;

internal sealed record NativeAudioSelection(int Ordinal,int ContainerStreamIndex,int NativeId,object Track,int AudioStreamCount)
{
    internal const string NativeDecodingState="native-decoding",SingleStreamBoundState="single-stream-bound";
    // The source catalog supplies an optional startup hint only. The fresh
    // target's own metadata and player tracks remain authoritative.
    internal static int NativeHint(object source,int ordinal)
    {
        try{return Resolve(source,ordinal)?.NativeId??-1;}
        catch(Exception error) when(error is InvalidOperationException or InvalidDataException or NotSupportedException){return -1;}
    }
    internal static NativeAudioSelection? Resolve(object viewModel,int ordinal)
    {
        if(ordinal<0)throw new InvalidDataException("Processing audio ordinal is invalid");
        var info=ReflectionAccess.Get(viewModel,"_mediaInfo");if(info is null)return null;
        if(ReflectionAccess.Get(info,"Tracks") is not IEnumerable raw)throw new NotSupportedException("Native media audio catalog unavailable");
        var media=raw.Cast<object>().ToArray();
        var audio=media.Where(t=>ReflectionAccess.Get(t,"TrackType")?.ToString()=="Audio").ToArray();
        if(audio.Length==0)throw new InvalidDataException("The media has no verifiable audio streams");
        var indexed=audio.Select(t=>t.GetType().GetProperty("StreamIndex") is not null).ToArray();
        if(indexed.Any(value=>value)&&!indexed.All(value=>value))throw new NotSupportedException("Native media stream indices are incomplete");
        // 5.2/5.3 declare StreamIndex but their parser leaves every value -1;
        // 5.1 has no member. Partly populated/invalid indices are not legacy.
        var legacy=!indexed[0]||audio.All(t=>ReflectionAccess.Get(t,"StreamIndex") is -1);
        // SE 5.1-5.3 retain every parsed Stream line in container order, but
        // discard its numeric index. Treat positions as candidates only: the
        // complete audio index set must match the player's own FFmpeg indices.
        // A skipped/unreadable stream or external/hidden audio fails closed.
        var indexes=legacy?media.Select((track,index)=>(track,index)).Where(item=>ReflectionAccess.Get(item.track,"TrackType")?.ToString()=="Audio").Select(item=>item.index).ToArray():
            audio.Select(t=>ReflectionAccess.Get(t,"StreamIndex") is int index&&index>=0?index:throw new NotSupportedException("Native media stream indices are unavailable")).Order().ToArray();
        if(indexes.Distinct().Count()!=indexes.Length)throw new InvalidDataException("Media audio stream indices are ambiguous");
        if(ordinal>=indexes.Length)throw new InvalidDataException("Selected processing audio track is absent from the media");
        var tracks=PlayerTracks(viewModel);if(tracks is null||tracks.Length==0)return null;
        if(legacy)
        {
            var nativeIndexes=tracks.Select(t=>ReflectionAccess.Get(t,"FfIndex") is int index&&index>=0?index:throw new NotSupportedException("Native audio stream indices are unavailable")).Order().ToArray();
            if(!indexes.SequenceEqual(nativeIndexes))throw new NotSupportedException("Legacy media and native audio catalogs cannot be verified");
        }
        var selected=tracks.Where(t=>ReflectionAccess.Get(t,"FfIndex") is int index&&index==indexes[ordinal]).ToArray();
        if(selected.Length!=1||ReflectionAccess.Get(selected[0],"Id") is not int nativeId||nativeId<0)throw new InvalidDataException("Selected media stream cannot be mapped to one native audio track");
        if(tracks.Count(t=>ReflectionAccess.Get(t,"Id") is int id&&id==nativeId)!=1)throw new InvalidDataException("Native audio track identity is ambiguous");
        return new(ordinal,indexes[ordinal],nativeId,selected[0],audio.Length);
    }
    internal void Select(object viewModel)
    {
        if(IsBound(viewModel))return;
        ReflectionAccess.Call(viewModel,ReflectionAccess.Method(viewModel.GetType(),"PickAudioTrack",1),Track);
    }
    internal bool IsBound(object viewModel)=>ReadBindingState(viewModel) is not null;
    internal string? ReadBindingState(object viewModel)
    {
        var current=ReflectionAccess.Get(viewModel,"_audioTrack");
        if(current is null||ReflectionAccess.Get(current,"Id") is not int id||id!=NativeId||ReflectionAccess.Get(current,"FfIndex") is not int stream||stream!=ContainerStreamIndex)return null;
        var player=Player(viewModel);var tracks=ReadPlayerTracks(player);if(tracks is null)return null;
        var matches=tracks.Where(t=>ReflectionAccess.Get(t,"Id") is int native&&native==NativeId&&ReflectionAccess.Get(t,"FfIndex") is int ff&&ff==ContainerStreamIndex).ToArray();
        if(matches.Length!=1)return null;
        if(player is not null&&Mac51AudioSelection.Supports(player.GetType()))
        {
            if(Mac51AudioSelection.IsSelected(player,tracks,NativeId,ContainerStreamIndex))return NativeDecodingState;
        }
        else if(ReflectionAccess.Get(matches[0],"IsSelected") is true)
            return tracks.Count(t=>ReflectionAccess.Get(t,"IsSelected") is true)==1?NativeDecodingState:null;
        // mpv's selected flag means currently decoded, and can be false when
        // audio output is unavailable. Exactly one verified media/native audio
        // stream and an identical VM choice still bind processing unambiguously;
        // this state makes no claim about active decoding or audible playback.
        if(Ordinal!=0||AudioStreamCount!=1||tracks.Length!=1)return null;
        var verified=Resolve(viewModel,Ordinal);
        return verified is {AudioStreamCount:1}&&verified.NativeId==NativeId&&verified.ContainerStreamIndex==ContainerStreamIndex?SingleStreamBoundState:null;
    }
    private static object[]? PlayerTracks(object viewModel)=>ReadPlayerTracks(Player(viewModel));
    private static object? Player(object viewModel)
    {
        if(!ReflectionAccess.HasUniqueMethod(viewModel.GetType(),"GetVideoPlayerControl",0))throw new NotSupportedException("Native media player lookup unavailable");
        var control=ReflectionAccess.Call(viewModel,ReflectionAccess.Method(viewModel.GetType(),"GetVideoPlayerControl",0));
        return control is null?null:ReflectionAccess.Get(control,"VideoPlayer");
    }
    private static object[]? ReadPlayerTracks(object? player)
    {
        if(player is null)return null;
        var tracks=ReflectionAccess.Call(player,ReflectionAccess.Method(player.GetType(),"GetAudioTracks",0));
        return tracks is IEnumerable list?list.Cast<object>().ToArray():throw new NotSupportedException("Native audio track list unavailable");
    }
}
