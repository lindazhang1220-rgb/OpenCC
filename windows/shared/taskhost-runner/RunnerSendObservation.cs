using System.Collections.Concurrent;
using System.Diagnostics;

internal static class RunnerSendObservation
{
    private sealed class Totals {internal long Count; internal double LockWait,Serialize,Write,Flush;}
    private static readonly ConcurrentDictionary<string,Totals> Runs=new(StringComparer.Ordinal);
    internal static void Add(string? id,long waiting,long acquired,long serialized,long written,long flushed)
    {
        if(id is null)return;
        var total=Runs.GetOrAdd(id,_=>new());
        lock(total){total.Count++;total.LockWait+=Stopwatch.GetElapsedTime(waiting,acquired).TotalSeconds;total.Serialize+=Stopwatch.GetElapsedTime(acquired,serialized).TotalSeconds;total.Write+=Stopwatch.GetElapsedTime(serialized,written).TotalSeconds;total.Flush+=Stopwatch.GetElapsedTime(written,flushed).TotalSeconds;}
    }
    internal static object? Take(string id)
    {
        if(!Runs.TryRemove(id,out var total))return null;
        lock(total)return new {schema="OpenCC.RunnerSendObservation/1",through="event frames before terminal publication",frames=total.Count,lockWaitSeconds=total.LockWait,serializeSeconds=total.Serialize,writeSeconds=total.Write,flushSeconds=total.Flush};
    }
}
