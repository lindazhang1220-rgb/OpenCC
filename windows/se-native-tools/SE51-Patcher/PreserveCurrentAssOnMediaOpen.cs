using Mono.Cecil;
using Mono.Cecil.Cil;
using Mono.Cecil.Rocks;

internal static class PreserveCurrentAssOnMediaOpen
{
    private const string MainViewModel = "Nikse.SubtitleEdit.Features.Main.MainViewModel";
    private const string ScopeField = "_openCcCurrentSourceMediaPath";
    private const string ScopeMethod = "OpenCcPreservesAssOnCurrentMediaOpen";

    internal static void Patch(ModuleDefinition module)
    {
        if (module.Mvid != Guid.Parse("520bccee-8ae0-4048-8c70-edcdccdcdf91") &&
            module.Mvid != Guid.Parse("b9ac1843-b2e0-4ef7-b256-25570497684f"))
        {
            return;
        }

        var vm = module.Types.Single(type => type.FullName == MainViewModel);
        var mediaInfo = vm.Methods.Single(method => method.Name == "GetMediaInformation" &&
            !method.IsStatic && method.ReturnType.FullName == "System.Void" && method.HasBody &&
            method.Parameters.Count == 1 && method.Parameters[0].ParameterType.FullName == "System.String");
        if (vm.Fields.Any(field => field.Name == ScopeField) || vm.Methods.Any(method => method.Name == ScopeMethod))
        {
            throw new InvalidOperationException("The SE 5.1 current-source ASS guard is already present.");
        }

        mediaInfo.Body.SimplifyMacros();
        var setResolution = mediaInfo.Body.Instructions.Single(instruction => instruction.OpCode == OpCodes.Call &&
            instruction.Operand is MethodReference target && target.DeclaringType.FullName == MainViewModel &&
            target.Name == "SetAssaResolution" && target.ReturnType.FullName == "System.Void" &&
            target.Parameters.Count == 1 && target.Parameters[0].ParameterType.FullName == "System.Boolean");
        var nativeReceiver = setResolution.Previous.Previous;
        var nativeBranch = nativeReceiver.Previous;
        var skipResolution = setResolution.Next;
        if (nativeReceiver.OpCode != OpCodes.Ldarg || nativeReceiver.Operand != mediaInfo.Body.ThisParameter ||
            setResolution.Previous.OpCode != OpCodes.Ldc_I4 || !Equals(setResolution.Previous.Operand, 1) ||
            nativeBranch.OpCode != OpCodes.Brfalse || nativeBranch.Operand != skipResolution ||
            nativeBranch.Previous.Operand is not MethodReference isAss || isAss.Name != "get_IsFormatAssa" ||
            isAss.DeclaringType.FullName != MainViewModel || skipResolution.OpCode != OpCodes.Leave)
        {
            throw new NotSupportedException("The verified SE 5.1 automatic ASS resolution call site differs.");
        }

        // Instance field binds the scope to this window. AsyncLocal lets only
        // the native work queued by the owning media-open call inherit its path.
        var asyncLocalType = typeof(AsyncLocal<string>);
        var field = new FieldDefinition(ScopeField, FieldAttributes.Private, module.ImportReference(asyncLocalType));
        vm.Fields.Add(field);
        var guard = new MethodDefinition(ScopeMethod, MethodAttributes.Private | MethodAttributes.HideBySig,
            module.TypeSystem.Boolean);
        guard.Parameters.Add(new ParameterDefinition("videoFileName", ParameterAttributes.None, module.TypeSystem.String));
        vm.Methods.Add(guard);
        var comparePath = module.ImportReference(typeof(string).GetMethod(nameof(string.Equals),
            [typeof(string), typeof(string), typeof(StringComparison)])!);
        var getScopePath = module.ImportReference(asyncLocalType.GetProperty(nameof(AsyncLocal<string>.Value))!.GetMethod!);
        var guardIl = guard.Body.GetILProcessor();
        var compare = Instruction.Create(OpCodes.Callvirt, getScopePath);
        var loadPath = Instruction.Create(OpCodes.Ldarg_1);
        guardIl.Emit(OpCodes.Ldarg_0);
        guardIl.Emit(OpCodes.Ldfld, field);
        guardIl.Emit(OpCodes.Dup);
        guardIl.Emit(OpCodes.Brtrue_S, compare);
        guardIl.Emit(OpCodes.Pop);
        guardIl.Emit(OpCodes.Ldc_I4_0);
        guardIl.Emit(OpCodes.Ret);
        guardIl.Append(compare);
        guardIl.Emit(OpCodes.Dup);
        guardIl.Emit(OpCodes.Brtrue_S, loadPath);
        guardIl.Emit(OpCodes.Pop);
        guardIl.Emit(OpCodes.Ldc_I4_0);
        guardIl.Emit(OpCodes.Ret);
        guardIl.Append(loadPath);
        guardIl.Emit(OpCodes.Ldc_I4, (int)StringComparison.Ordinal);
        guardIl.Emit(OpCodes.Call, comparePath);
        guardIl.Emit(OpCodes.Ret);

        var mediaIl = mediaInfo.Body.GetILProcessor();
        mediaIl.InsertBefore(nativeReceiver, Instruction.Create(OpCodes.Ldarg_0));
        mediaIl.InsertBefore(nativeReceiver, Instruction.Create(OpCodes.Ldarg_1));
        mediaIl.InsertBefore(nativeReceiver, Instruction.Create(OpCodes.Call, guard));
        mediaIl.InsertBefore(nativeReceiver, Instruction.Create(OpCodes.Brtrue, skipResolution));
        mediaInfo.Body.OptimizeMacros();
    }
}
