using System.Diagnostics;
using System.Text.Json;

namespace OpenCC.SE.Adapter;

// Optional data for the existing operation diagnostic record. These clocks
// never authorize a mutation and never replace the external apply stopwatch.
internal sealed class OperationObservation(string role,string origin="operation-diagnostic-entry")
{
    private readonly long _origin=Stopwatch.GetTimestamp();
    private readonly string _domain=Guid.NewGuid().ToString("N");
    private readonly object _gate=new();
    private readonly List<Phase> _phases=[];
    private readonly Dictionary<string,int> _counts=new(StringComparer.Ordinal);
    private JsonElement? _child;
    internal string? OperationId{get;set;}
    internal IDisposable Measure(string name,string? parent=null)
    {
        var phase=new Phase(name,parent,Stopwatch.GetTimestamp());
        lock(_gate)_phases.Add(phase);
        return new Measurement(this,phase);
    }
    internal void Count(string name,int amount=1){lock(_gate)_counts[name]=_counts.GetValueOrDefault(name)+amount;}
    internal void ReadChild(JsonElement reply)
    {
        if(reply.TryGetProperty("targetObservation",out var child)&&child.ValueKind==JsonValueKind.Object)
            lock(_gate)_child=child.Clone();
    }
    internal object Snapshot(string terminal)
    {
        lock(_gate)return new {
            processId=Environment.ProcessId,operationId=OperationId,role,origin,
            clockDomain="process:"+Environment.ProcessId+"/local:"+_domain,
            unit="ms",localElapsedMs=Stopwatch.GetElapsedTime(_origin).TotalMilliseconds,terminal,
            phases=_phases.Select(p=>new{name=p.Name,parentPhase=p.Parent,
                startElapsedMs=Stopwatch.GetElapsedTime(_origin,p.Start).TotalMilliseconds,
                elapsedMs=p.End is long end?(double?)Stopwatch.GetElapsedTime(p.Start,end).TotalMilliseconds:null,
                scopeClosed=p.End.HasValue}).ToArray(),
            counters=new Dictionary<string,int>(_counts,StringComparer.Ordinal)};
    }
    internal object Envelope(string terminal)
    {
        lock(_gate)return new{schema="OpenCC.SE.TargetOperationObservation/1",nestedPhases=true,
            phaseDurationsAreAdditive=false,crossProcessClockOriginsComparable=false,
            parent=Snapshot(terminal),childObservationAvailable=_child.HasValue,child=_child};
    }
    private sealed class Phase(string name,string? parent,long start)
    {internal string Name=name;internal string? Parent=parent;internal long Start=start;internal long? End;}
    private sealed class Measurement(OperationObservation owner,Phase phase):IDisposable
    {
        private int _closed;
        public void Dispose(){if(Interlocked.Exchange(ref _closed,1)!=0)return;lock(owner._gate)phase.End=Stopwatch.GetTimestamp();}
    }
}
