using System.Buffers.Binary;
using System.IO.Compression;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using Mono.Cecil;
using Mono.Cecil.Cil;
using Mono.Cecil.Rocks;

if(args.Length!=3){Console.Error.WriteLine("Usage: OpenCC.SE.Patcher <source-exe> <bootstrap-dll> <new-output-exe>");return 2;}
var source=Path.GetFullPath(args[0]);var bootstrap=Path.GetFullPath(args[1]);var output=Path.GetFullPath(args[2]);
if(StringComparer.OrdinalIgnoreCase.Equals(source,output)||File.Exists(output))throw new InvalidOperationException("Source and output must be distinct; preserve existing files");
var original=File.ReadAllBytes(source);var signature=Convert.FromHexString("8b1202b96a612038727b930214d7a03213f5b9e6efae3318ee3b2dce24b36aae");
// Exact inspected official identities only. These are staging artifacts;
// each version requires separate host QA, and Mac also needs proper signing.
var targets=new Dictionary<string,(string Assembly,string Platform)>(StringComparer.Ordinal) {
    // Verified unsigned derivative of the official ARM64 5.5.0-beta14 executable.
    ["80a6cc166472030036c2e17c9ce7b40494339abbac7c48d1cde5043e00ec7356"]=("4f880ab2fe2b1d5c63876a01966a6580cd65012acf34f6aac5f39a7aaf245036","macos-arm64"),
    ["4658bb8ba12b4648243840a871627880ef5d340c3777cfa817680c6b195c194b"]=("743b8cc4451745a08239e81752a296b51495399ba81239847ffc6c84d8b4f9c9","macos-arm64"),
    // Exact derivative of the official Mac host after macOS codesign --remove-signature;
    // the managed bundle was independently verified before allowing this staging input.
    ["ab5e9e8f7ceee7a934c476faeff18d82c2f7180275f16436b134c3860d3acca5"]=("743b8cc4451745a08239e81752a296b51495399ba81239847ffc6c84d8b4f9c9","macos-arm64"),
    // Locally stripped exact Mac 5.1–5.3 derivatives. Bundle contents are
    // independently checked; each candidate still needs macOS signing/QA.
    // The official 5.1 and 5.2 disk images also yield these exact Mach-O files
    // after stripping their publisher signatures. Keep the original managed assembly pins.
    ["1011781360aab8054c10d76db5bd7e0a6ac495c9155823aad02d54272fd28048"]=("620386a7c53343d437d91f7c946ab8a200d8bc10f6d42725b7eb2e72017f164e","macos-arm64"),
    ["a58c12ca264dc1199ed65a55d767bf7a150d80a7c1c85cb5ca0d351009f6ee09"]=("6d22b27cbc254c1aef86db0efda48671f92e75588ad45fd773485b1969a6efa2","macos-arm64"),
    ["13b181fd97f38be5f187503020a67a3858cf7f075f3f063e584a9a3774c14c14"]=("620386a7c53343d437d91f7c946ab8a200d8bc10f6d42725b7eb2e72017f164e","macos-arm64"),
    ["d245d869ad901e9477e6c39bf81f0f124a9c9e801eabb10ea2ee0ac4722a3b85"]=("6d22b27cbc254c1aef86db0efda48671f92e75588ad45fd773485b1969a6efa2","macos-arm64"),
    ["88a3cb705cfc3c1f451f794d2c183daf9b5967824c0e1aac4118dc8d0f66395d"]=("26a36488c42e90964e9b3fce6e4b5425f2ae52aaff48388b5acda6e062267713","macos-arm64")
};
const string expectedBootstrap="3aca58e8448107785cb7d7030f7d8e4753232750813a4f5af144dc8839e8cc0f";
if(!targets.TryGetValue(Convert.ToHexStringLower(SHA256.HashData(original)),out var targetInfo))
{
    Console.Error.WriteLine("Unknown official host identity");
    return 1;
}
var expectedAssembly=targetInfo.Assembly;
if(targetInfo.Platform=="windows-x64")
{
    if(original.Length<64||original[0]!=(byte)'M'||original[1]!=(byte)'Z')throw new InvalidDataException("Windows target is not PE");
    var pe=BinaryPrimitives.ReadInt32LittleEndian(original.AsSpan(0x3c,4));
    if(pe<0||pe>original.Length-6||BinaryPrimitives.ReadUInt32LittleEndian(original.AsSpan(pe,4))!=0x00004550||BinaryPrimitives.ReadUInt16LittleEndian(original.AsSpan(pe+4,2))!=0x8664)throw new InvalidDataException("Windows target is not x64 PE");
}
else if(original.Length<8||BinaryPrimitives.ReadUInt32LittleEndian(original.AsSpan(0,4))!=0xfeedfacf||BinaryPrimitives.ReadUInt32LittleEndian(original.AsSpan(4,4))!=0x0100000c)throw new InvalidDataException("Mac target is not arm64 Mach-O");
if(!StringComparer.Ordinal.Equals(Convert.ToHexStringLower(SHA256.HashData(File.ReadAllBytes(bootstrap))),expectedBootstrap))throw new NotSupportedException("Bootstrap identity differs from the verified build");
int marker=original.AsSpan().IndexOf(signature);if(marker<8)throw new InvalidDataException("Not a recognized single-file bundle");
long manifestOffset=BinaryPrimitives.ReadInt64LittleEndian(original.AsSpan(marker-8,8));
using var stream=new MemoryStream(original,false);using var reader=new BinaryReader(stream,Encoding.UTF8,true);stream.Position=manifestOffset;
var major=reader.ReadUInt32();var minor=reader.ReadUInt32();int count=reader.ReadInt32();var bundleId=reader.ReadString();
if(major!=6||minor!=0||count<=0||count>10000||bundleId.Length is <1 or >64)throw new NotSupportedException("Unsupported bundle structure");
var header=new long[5];for(int i=0;i<header.Length;i++)header[i]=reader.ReadInt64();
var entries=new List<Entry>();var names=new HashSet<string>(StringComparer.Ordinal);
for(int i=0;i<count;i++)
{
    var entry=new Entry(reader.ReadInt64(),reader.ReadInt64(),reader.ReadInt64(),reader.ReadByte(),reader.ReadString());
    if(entry.Offset<0||entry.Size<0||entry.Compressed<0||entry.Offset>original.LongLength-(entry.Compressed==0?entry.Size:entry.Compressed)||!names.Add(entry.Name))throw new InvalidDataException("Invalid bundle entry");
    entries.Add(entry);
}
var target=entries.SingleOrDefault(e=>e.Name=="SubtitleEdit.dll")??throw new NotSupportedException("SubtitleEdit managed assembly missing");
byte[] unpacked;
if(target.Compressed==0)unpacked=original.AsSpan(checked((int)target.Offset),checked((int)target.Size)).ToArray();
else {using var packed=new MemoryStream(original,checked((int)target.Offset),checked((int)target.Compressed),false);using var decompressor=new DeflateStream(packed,CompressionMode.Decompress);using var decoded=new MemoryStream();decompressor.CopyTo(decoded);unpacked=decoded.ToArray();}
if(unpacked.LongLength!=target.Size)throw new InvalidDataException("Managed assembly length differs");
if(!StringComparer.Ordinal.Equals(Convert.ToHexStringLower(SHA256.HashData(unpacked)),expectedAssembly))throw new NotSupportedException("Bundled managed target identity differs");
byte[] patched;
// Cecil needs the host's own managed dependencies for metadata resolution.
// Extract only to a fresh private temporary directory; never load or execute them.
var tempRoot=Path.GetFullPath(Path.GetTempPath());
var scratch=Path.Combine(tempRoot,"OpenCC.SE.Patcher."+Guid.NewGuid().ToString("N"));
if(!Path.GetFullPath(scratch).StartsWith(tempRoot,StringComparison.OrdinalIgnoreCase))throw new IOException("Scratch directory escaped temp root");
Directory.CreateDirectory(scratch);
try
{
  foreach(var entry in entries.Where(e=>e.Name.EndsWith(".dll",StringComparison.OrdinalIgnoreCase)))
  {
    var name=Path.GetFileName(entry.Name);if(string.IsNullOrEmpty(name))throw new InvalidDataException("Invalid assembly name");
    var dest=Path.Combine(scratch,name);if(File.Exists(dest))throw new InvalidDataException("Ambiguous bundled assembly name");
    var segment=original.AsSpan(checked((int)entry.Offset),checked((int)(entry.Compressed==0?entry.Size:entry.Compressed))).ToArray();
    if(entry.Compressed!=0){using var input=new MemoryStream(segment,false);using var inflate=new DeflateStream(input,CompressionMode.Decompress);using var decoded=new MemoryStream();inflate.CopyTo(decoded);segment=decoded.ToArray();}
    if(segment.LongLength!=entry.Size)throw new InvalidDataException("Bundled dependency length differs");File.WriteAllBytes(dest,segment);
  }
  using var resolver=new DefaultAssemblyResolver();resolver.AddSearchDirectory(scratch);resolver.AddSearchDirectory(System.Runtime.InteropServices.RuntimeEnvironment.GetRuntimeDirectory());
  using var moduleStream=new MemoryStream(unpacked,false);
  using var module=ModuleDefinition.ReadModule(moduleStream,new ReaderParameters{InMemory=true,AssemblyResolver=resolver});
    if(module.Assembly.Name.HasPublicKey||(module.Attributes&Mono.Cecil.ModuleAttributes.StrongNameSigned)!=0)throw new NotSupportedException("Strong-named assembly requires a compatible signing strategy");
    const string resource="OpenCC.SE.Bootstrap.dll";
    if(module.Resources.Any(r=>r.Name==resource))throw new InvalidOperationException("OpenCC bootstrap already present");
    var type=module.Types.Single(t=>t.FullName=="Nikse.SubtitleEdit.Features.Main.MainView");
    var viewField=type.Fields.Single(f=>f.Name=="_vm"&&f.FieldType.FullName=="Nikse.SubtitleEdit.Features.Main.MainViewModel");
    var build=type.Methods.Single(m=>m.Name=="Build"&&!m.IsStatic&&m.Parameters.Count==0&&m.HasBody);
    var calls=build.Body.Instructions.Where(i=>i.OpCode==OpCodes.Call&&i.Operand is MethodReference m&&m.DeclaringType.FullName=="Nikse.SubtitleEdit.Features.Main.Layout.InitMenu"&&m.Name=="Make"&&m.Parameters.Count==1&&m.Parameters[0].ParameterType.FullName==viewField.FieldType.FullName).ToArray();
    if(calls.Length!=1||build.Body.ExceptionHandlers.Count!=0)throw new NotSupportedException("Expected unique unguarded menu initialization");
    var bootstrapBytes=File.ReadAllBytes(bootstrap);module.Resources.Add(new EmbeddedResource(resource,Mono.Cecil.ManifestResourceAttributes.Private,bootstrapBytes));
    build.Body.SimplifyMacros();
    if(type.Methods.Any(m=>m.Name=="OpenCcAttachGuarded"))throw new InvalidOperationException("OpenCC helper already exists");
    // The native Build keeps a DockPanel on its evaluation stack at this point.
    // A try/leave in Build would clear that live value and invalidate the method.
    // A separate helper owns the guarded code; Build only passes _vm to it and
    // therefore leaves every pre-existing evaluation-stack value untouched.
    var helper=new MethodDefinition("OpenCcAttachGuarded",Mono.Cecil.MethodAttributes.Private|Mono.Cecil.MethodAttributes.Static|Mono.Cecil.MethodAttributes.HideBySig,module.TypeSystem.Void);
    helper.Parameters.Add(new ParameterDefinition("viewModel",Mono.Cecil.ParameterAttributes.None,module.TypeSystem.Object));
    helper.Body.InitLocals=true;type.Methods.Add(helper);
    var resourceStream=new VariableDefinition(module.ImportReference(typeof(Stream)));var memory=new VariableDefinition(module.ImportReference(typeof(MemoryStream)));helper.Body.Variables.Add(resourceStream);helper.Body.Variables.Add(memory);
    var assemblyType=typeof(Assembly);var typeType=typeof(Type);var methodBaseType=typeof(MethodBase);
    var getExecuting=module.ImportReference(assemblyType.GetMethod(nameof(Assembly.GetExecutingAssembly),Type.EmptyTypes)!);
    var getResource=module.ImportReference(assemblyType.GetMethod(nameof(Assembly.GetManifestResourceStream),[typeof(string)])!);
    var memoryCtor=module.ImportReference(typeof(MemoryStream).GetConstructor(Type.EmptyTypes)!);
    var copy=module.ImportReference(typeof(Stream).GetMethod(nameof(Stream.CopyTo),[typeof(Stream)])!);
    var toArray=module.ImportReference(typeof(MemoryStream).GetMethod(nameof(MemoryStream.ToArray),Type.EmptyTypes)!);
    var load=module.ImportReference(assemblyType.GetMethod(nameof(Assembly.Load),[typeof(byte[])])!);
    var getType=module.ImportReference(assemblyType.GetMethod(nameof(Assembly.GetType),[typeof(string)])!);
    var getMethod=module.ImportReference(typeType.GetMethod(nameof(Type.GetMethod),[typeof(string)])!);
    var invoke=module.ImportReference(methodBaseType.GetMethod(nameof(MethodBase.Invoke),[typeof(object),typeof(object[])])!);
    var buildIl=build.Body.GetILProcessor();var next=calls[0].Next??throw new InvalidDataException("Missing instruction after menu setup");
    buildIl.InsertBefore(next,Instruction.Create(OpCodes.Ldarg_0));buildIl.InsertBefore(next,Instruction.Create(OpCodes.Ldfld,viewField));buildIl.InsertBefore(next,Instruction.Create(OpCodes.Call,helper));
    var il=helper.Body.GetILProcessor();
    var start=Instruction.Create(OpCodes.Call,getExecuting);var handler=Instruction.Create(OpCodes.Pop);var after=Instruction.Create(OpCodes.Nop);
    Instruction[] injected=[start,Instruction.Create(OpCodes.Ldstr,resource),Instruction.Create(OpCodes.Callvirt,getResource),Instruction.Create(OpCodes.Stloc,resourceStream),Instruction.Create(OpCodes.Newobj,memoryCtor),Instruction.Create(OpCodes.Stloc,memory),Instruction.Create(OpCodes.Ldloc,resourceStream),Instruction.Create(OpCodes.Ldloc,memory),Instruction.Create(OpCodes.Callvirt,copy),Instruction.Create(OpCodes.Ldloc,memory),Instruction.Create(OpCodes.Callvirt,toArray),Instruction.Create(OpCodes.Call,load),Instruction.Create(OpCodes.Ldstr,"OpenCC.SE.Bootstrap.Entry"),Instruction.Create(OpCodes.Callvirt,getType),Instruction.Create(OpCodes.Ldstr,"Attach"),Instruction.Create(OpCodes.Callvirt,getMethod),Instruction.Create(OpCodes.Ldnull),Instruction.Create(OpCodes.Ldc_I4_1),Instruction.Create(OpCodes.Newarr,module.TypeSystem.Object),Instruction.Create(OpCodes.Dup),Instruction.Create(OpCodes.Ldc_I4_0),Instruction.Create(OpCodes.Ldarg_0),Instruction.Create(OpCodes.Stelem_Ref),Instruction.Create(OpCodes.Callvirt,invoke),Instruction.Create(OpCodes.Pop),Instruction.Create(OpCodes.Leave,after),handler,Instruction.Create(OpCodes.Leave,after),after,Instruction.Create(OpCodes.Ret)];
    foreach(var instruction in injected)il.Append(instruction);
    helper.Body.ExceptionHandlers.Add(new ExceptionHandler(ExceptionHandlerType.Catch){CatchType=module.ImportReference(typeof(Exception)),TryStart=start,TryEnd=handler,HandlerStart=handler,HandlerEnd=after});
  helper.Body.OptimizeMacros();build.Body.OptimizeMacros();
  PreserveCurrentAssOnMediaOpen.Patch(module);
  ResetOriginalEditModeOnDocumentReset.Patch(module);
  using var bytes=new MemoryStream();module.Write(bytes);patched=bytes.ToArray();
}
finally{Directory.Delete(scratch,true);}
var patchedHash=Convert.ToHexStringLower(SHA256.HashData(patched));var newId=patchedHash[..12];
// .NET single-file bundle assembly alignment for Windows and macOS arm64.
const int assemblyAlignment=4096;
using var result=new MemoryStream();result.Write(original);var padding=checked((int)((assemblyAlignment-result.Position%assemblyAlignment)%assemblyAlignment));result.Write(new byte[padding]);long patchedOffset=result.Position;result.Write(patched);long newManifest=result.Position;
using(var writer=new BinaryWriter(result,Encoding.UTF8,true))
{
    writer.Write(major);writer.Write(minor);writer.Write(count);writer.Write(newId);foreach(var value in header)writer.Write(value);
    foreach(var e in entries){writer.Write(e.Name==target.Name?patchedOffset:e.Offset);writer.Write(e.Name==target.Name?patched.LongLength:e.Size);writer.Write(e.Name==target.Name?0L:e.Compressed);writer.Write(e.Type);writer.Write(e.Name);}
}
BinaryPrimitives.WriteInt64LittleEndian(result.GetBuffer().AsSpan(marker-8,8),newManifest);
using(var destination=new FileStream(output,FileMode.CreateNew,FileAccess.Write,FileShare.None)){result.Position=0;result.CopyTo(destination);destination.Flush(true);}
Console.WriteLine(JsonSerializer.Serialize(new{source,sourceSha256=Convert.ToHexStringLower(SHA256.HashData(original)),output,outputSha256=Convert.ToHexStringLower(SHA256.HashData(File.ReadAllBytes(output))),platform=targetInfo.Platform,assemblyAlignment,patchedOffset,originalAssemblySha256=Convert.ToHexStringLower(SHA256.HashData(unpacked)),patchedAssemblySha256=patchedHash,bootstrapSha256=Convert.ToHexStringLower(SHA256.HashData(File.ReadAllBytes(bootstrap))),bundleEntries=count,originalBundleId=bundleId,newBundleId=newId,hostExecuted=false,installed=false,requiresMacSigning=targetInfo.Platform=="macos-arm64"}));
return 0;
internal sealed record Entry(long Offset,long Size,long Compressed,byte Type,string Name);

