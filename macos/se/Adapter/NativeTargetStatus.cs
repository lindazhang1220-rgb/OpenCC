using System.Collections;
using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.Text.Json;
using OpenCC.SE.Installation;

namespace OpenCC.SE.Adapter;

// Presentation owned by this authenticated, empty Mac 5.1 target only. Uses
// its existing footer, not another window or a document/protocol identity field.
internal sealed class NativeTargetStatus
{
    private readonly object _vm;
    private readonly IHostUiDispatcher _dispatcher;
    private readonly TargetStatusText _text;
    private readonly Stopwatch _elapsed=Stopwatch.StartNew();
    private readonly CancellationTokenSource _stop=new();
    private string _restore;
    private readonly int _uiThread=Environment.CurrentManagedThreadId;
    private readonly List<(object Owner,string Name,object? Before,object? Applied)> _changes=[];
    private string _phase="waiting",_last="";
    private int _stopped;
    private bool _layout,_loaded;
    private NativeTargetStatus(object vm,IHostUiDispatcher dispatcher,TargetStatusText text)
    {
        _vm=vm;_dispatcher=dispatcher;_text=text;_restore=ReflectionAccess.Get(vm,"StatusTextLeft") as string??"";
        if(vm is INotifyPropertyChanged notify)notify.PropertyChanged+=NativeStatusChanged;
        try{Render();}catch{StopOnUi();throw;}
    }
    internal static NativeTargetStatus? BeforeLoaded(SeSession target,IHostUiDispatcher dispatcher)
    {
        if(target.ViewModel.GetType().Module.ModuleVersionId!=new Guid("b9ac1843-b2e0-4ef7-b256-25570497684f"))return null;
        try
        {
            var text=TargetStatusText.Load(HostUiPresentation.Read(target.ViewModel).UiLocale);
            var status=new NativeTargetStatus(target.ViewModel,dispatcher,text);
            target.Disposed+=status.StopOnUi;
            return status;
        }
        catch(Exception error){Debug.WriteLine("OpenCC native target status unavailable: "+error.Message);return null;}
    }
    internal static NativeTargetStatus ForComponent(object vm,IHostUiDispatcher dispatcher,TargetStatusText text)=>new(vm,dispatcher,text);
    internal void AfterLoaded()
    {
        if(Volatile.Read(ref _stopped)!=0)return;
        _loaded=true;
        try{Render();_ = RunAsync();}
        catch(Exception error){try{StopOnUi();}catch(Exception){}Debug.WriteLine("OpenCC native footer layout unavailable: "+error.Message);}
    }
    internal async Task SetPhaseAsync(string phase)
    {
        try{await _dispatcher.InvokeAsync(()=>{if(Volatile.Read(ref _stopped)==0){_phase=phase;Render();}return true;},CancellationToken.None).ConfigureAwait(false);}
        catch(Exception error)
        {
            Debug.WriteLine("OpenCC native target stage unavailable: "+error.Message);
            try{await StopAsync().ConfigureAwait(false);}catch(Exception){}
        }
    }
    private async Task RunAsync()
    {
        try
        {
            while(true){await Task.Delay(250,_stop.Token).ConfigureAwait(false);await _dispatcher.InvokeAsync(()=>{if(Volatile.Read(ref _stopped)==0)Render();return true;},_stop.Token).ConfigureAwait(false);}
        }
        catch(OperationCanceledException){}
        catch(Exception error){Debug.WriteLine("OpenCC native target status update ended: "+error.Message);}
    }
    private void Render()
    {
        if(Volatile.Read(ref _stopped)!=0)return;
        // This host's native ShowStatus fades/clears the same footer. Cancel
        // only the target's current fade while the operation owns this slot.
        if(ReflectionAccess.Get(_vm,"_statusFadeCts") is CancellationTokenSource fade)
            try{fade.Cancel();}catch(ObjectDisposedException){}
        var label=ReflectionAccess.Get(_vm,"StatusTextLeftLabel");
        if(_loaded&&label is not null)
        {
            if(!_layout){ConstrainFooter(label);_layout=true;}
            ReflectionAccess.Set(label,"Opacity",1d);ReflectionAccess.Set(label,"IsVisible",true);
        }
        _last=_text.Format(_phase,_elapsed.Elapsed);
        ReflectionAccess.Set(_vm,"StatusTextLeft",_last);
    }
    private void ConstrainFooter(object label)
    {
        // Verified native 5.1 footer has four columns; its status TextBlock is
        // column 2 (Auto). Star plus wrapping gives it bounded available space
        // and the existing Auto row grows with text. No font/style changes.
        var parent=ReflectionAccess.Get(label,"Parent");
        if(parent?.GetType().FullName!="Avalonia.Controls.Grid"||ReflectionAccess.Get(parent,"ColumnDefinitions") is not IEnumerable columns)throw new NotSupportedException("Native status footer shape differs");
        var all=columns.Cast<object>().ToArray();if(all.Length!=4)throw new NotSupportedException("Native status footer columns differ");
        var width=ReflectionAccess.Required(all[2],"Width");if(ReflectionAccess.Get(width,"IsAuto") is not true)throw new NotSupportedException("Native status footer width differs");
        var star=width.GetType().GetProperty("Star",System.Reflection.BindingFlags.Public|System.Reflection.BindingFlags.Static)?.GetValue(null)??throw new NotSupportedException("Native star layout unavailable");
        Change(all[2],"Width",star);
        var wrapping=label.GetType().GetProperty("TextWrapping")?.PropertyType??throw new NotSupportedException("Native status wrapping unavailable");
        Change(label,"TextWrapping",Enum.Parse(wrapping,"Wrap"));
        var alignment=label.GetType().GetProperty("HorizontalAlignment")?.PropertyType??throw new NotSupportedException("Native status alignment unavailable");
        Change(label,"HorizontalAlignment",Enum.Parse(alignment,"Stretch"));
        Change(label,"Opacity",1d);Change(label,"IsVisible",true);
    }
    private void Change(object owner,string name,object value)
    {
        var before=ReflectionAccess.Get(owner,name);ReflectionAccess.Set(owner,name,value);_changes.Add((owner,name,before,value));
    }
    private void NativeStatusChanged(object? sender,PropertyChangedEventArgs args)
    {
        if(Volatile.Read(ref _stopped)!=0||args.PropertyName is not (null or "" or "StatusTextLeft"))return;
        var current=ReflectionAccess.Get(_vm,"StatusTextLeft") as string??"";if(current==_last)return;
        _restore=current;
        if(Environment.CurrentManagedThreadId==_uiThread)Render();else _ = SetPhaseAsync(_phase);
    }
    internal Task StopAsync()=>_dispatcher.InvokeAsync(()=>{StopOnUi();return true;},CancellationToken.None);
    internal void StopOnUi()
    {
        if(Interlocked.Exchange(ref _stopped,1)!=0)return;
        _stop.Cancel();
        if(_vm is INotifyPropertyChanged notify)notify.PropertyChanged-=NativeStatusChanged;
        if(ReflectionAccess.Get(_vm,"StatusTextLeft") as string==_last)ReflectionAccess.Set(_vm,"StatusTextLeft",_restore);
        foreach(var change in _changes.AsEnumerable().Reverse())
            if(Equals(ReflectionAccess.Get(change.Owner,change.Name),change.Applied))ReflectionAccess.Set(change.Owner,change.Name,change.Before);
    }
}

internal sealed class TargetStatusText(IReadOnlyDictionary<string,string> phases,string elapsedLabel)
{
    internal static TargetStatusText Load(string? locale)
    {
        try{return FromConfiguration(File.ReadAllText(BundleConfiguration.Locate(AppContext.BaseDirectory)),locale);}
        catch(Exception error) when(error is IOException or UnauthorizedAccessException or JsonException or InvalidOperationException){return English();}
    }
    internal static TargetStatusText FromConfiguration(string json,string? locale)
    {
        using var document=JsonDocument.Parse(json);
        if(!document.RootElement.TryGetProperty("targetStatusText",out var texts)||texts.ValueKind!=JsonValueKind.Object)return English();
        var language=locale?.Split('-')[0];
        foreach(var key in new[]{locale,language,"en"}.Where(k=>!string.IsNullOrWhiteSpace(k)).Distinct(StringComparer.OrdinalIgnoreCase))
        {
            var pair=texts.EnumerateObject().FirstOrDefault(p=>p.Name.Equals(key,StringComparison.OrdinalIgnoreCase));
            if(pair.Value.ValueKind!=JsonValueKind.Object)continue;
            var values=new Dictionary<string,string>(StringComparer.Ordinal);var complete=true;
            foreach(var phase in new[]{"waiting","tools","media","audio","ready","applying","elapsed"})
            {
                if(!pair.Value.TryGetProperty(phase,out var text)||text.ValueKind!=JsonValueKind.String||text.GetString() is not {Length:>0 and <=300} value||value.Any(char.IsControl)){complete=false;break;}
                values.Add(phase,value);
            }
            if(complete)return new(values,values["elapsed"]);
        }
        return English();
    }
    internal string Format(string phase,TimeSpan elapsed)
    {
        var stage=phases.TryGetValue(phase,out var value)?value:phases["waiting"];
        var safe=elapsed<TimeSpan.Zero?TimeSpan.Zero:elapsed;
        var duration=(safe.Ticks/TimeSpan.TicksPerMinute).ToString("00",CultureInfo.InvariantCulture)+":"+safe.ToString(@"ss\.f",CultureInfo.InvariantCulture);
        return "OpenCC · "+stage+" · "+elapsedLabel+" "+duration;
    }
    private static TargetStatusText English()=>new(new Dictionary<string,string>{["waiting"]="Preparing result…",["tools"]="Checking media tools…",["media"]="Opening video…",["audio"]="Confirming audio track…",["ready"]="Waiting to return result…",["applying"]="Returning result…"},"Target elapsed");
}
