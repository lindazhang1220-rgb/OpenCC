using System.Reflection;
using System.Security.Cryptography;
using System.Text.Json;

namespace OpenCC.SE.Bootstrap;
public static class Entry
{
    // The injected loader also catches assembly-loading errors. This method catches
    // configuration/adapter errors so a missing adapter does not stop SE's menu.
    public static void Attach(object viewModel)
    {
        try
        {
            var config=Path.Combine(AppContext.BaseDirectory,"OpenCC.SE.Adapter.json");
            if(!File.Exists(config))return;
            using var json=JsonDocument.Parse(File.ReadAllBytes(config));
            var path=json.RootElement.GetProperty("adapterPath").GetString();
            var hash=json.RootElement.GetProperty("adapterSha256").GetString();
            if(path is null||!Path.IsPathFullyQualified(path)||hash is null||hash.Length!=64||!File.Exists(path))return;
            using var stream=File.OpenRead(path);var actual=Convert.ToHexStringLower(SHA256.HashData(stream));
            if(!StringComparer.Ordinal.Equals(actual,hash))return;
            var assembly=Assembly.LoadFrom(path);var type=assembly.GetType("OpenCC.SE.Adapter.Bridge",true)!;
            var method=type.GetMethod("Attach",BindingFlags.Public|BindingFlags.Static,null,[typeof(object)],null);
            method?.Invoke(null,[viewModel]);
        }
        catch(Exception){/* Preserve host startup. No model or UI process is launched here. */}
    }
}
