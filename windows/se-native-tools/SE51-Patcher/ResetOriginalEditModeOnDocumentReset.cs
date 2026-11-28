using Mono.Cecil;
using Mono.Cecil.Cil;
using Mono.Cecil.Rocks;

internal static class ResetOriginalEditModeOnDocumentReset
{
    private static readonly Guid Windows54Module = new("eea37806-f8a5-4b4d-8661-828e1da39c15");

    private static readonly Guid Mac54Module = new("d696a672-af7f-486f-bb74-7368d2e5b9b9");

    internal static void Patch(ModuleDefinition module)
    {
        if (module.Mvid != Windows54Module && module.Mvid != Mac54Module)
            return;

        var viewModel = module.Types.Single(type => type.FullName == "Nikse.SubtitleEdit.Features.Main.MainViewModel");
        var reset = viewModel.Methods.Single(method => method.Name == "ResetSubtitle" &&
            !method.IsStatic && method.HasBody && method.ReturnType.MetadataType == MetadataType.Void &&
            method.Parameters.Count == 1 &&
            method.Parameters[0].ParameterType.FullName == "Nikse.SubtitleEdit.Core.SubtitleFormats.SubtitleFormat");
        var original = viewModel.Fields.Single(field => field.Name == "_subtitleOriginal" &&
            field.FieldType.FullName == "Nikse.SubtitleEdit.Core.Common.Subtitle");
        var originalFileName = viewModel.Fields.Single(field => field.Name == "_subtitleFileNameOriginal" &&
            field.FieldType.MetadataType == MetadataType.String);
        var editBaseline = viewModel.Fields.Single(field => field.Name == "_subtitleOriginalBeforeEditMode" &&
            field.FieldType.FullName == original.FieldType.FullName);
        var wasReadOnly = viewModel.Fields.Single(field => field.Name == "_wasOriginalReadOnlyBeforeEditMode" &&
            field.FieldType.MetadataType == MetadataType.Boolean);
        var getEditMode = viewModel.Methods.Single(method => method.Name == "get_IsEditOriginalMode" &&
            !method.IsStatic && method.Parameters.Count == 0 && method.ReturnType.MetadataType == MetadataType.Boolean);
        var setEditMode = viewModel.Methods.Single(method => method.Name == "set_IsEditOriginalMode" &&
            !method.IsStatic && method.Parameters.Count == 1 &&
            method.Parameters[0].ParameterType.MetadataType == MetadataType.Boolean &&
            method.ReturnType.MetadataType == MetadataType.Void);

        reset.Body.SimplifyMacros();
        var replace = reset.Body.Instructions.Single(instruction =>
            instruction.OpCode == OpCodes.Stfld && instruction.Operand == original);
        var resume = replace.Next;
        var previousStore = replace.Previous?.Previous?.Previous;
        if (replace.Previous?.OpCode != OpCodes.Newobj ||
            replace.Previous.Operand is not MethodReference constructor ||
            constructor.Name != ".ctor" || constructor.Parameters.Count != 0 ||
            constructor.DeclaringType.FullName != original.FieldType.FullName ||
            previousStore?.OpCode != OpCodes.Stfld || previousStore.Operand != originalFileName ||
            previousStore.Previous?.OpCode != OpCodes.Ldsfld ||
            previousStore.Previous.Operand is not FieldReference { Name: "Empty" } empty ||
            empty.DeclaringType.FullName != "System.String" ||
            resume?.Next?.Next?.Operand is not MethodReference { Name: "GetFastHashOriginal" } originalHash ||
            originalHash.DeclaringType.FullName != viewModel.FullName ||
            reset.Body.Instructions.Any(instruction => instruction.Operand == setEditMode))
        {
            throw new NotSupportedException("The verified SE 5.4.0 document reset boundary differs.");
        }

        // SE has already discarded the previous original and its save binding.
        // Leave the old editor mode before publishing the new document.
        var il = reset.Body.GetILProcessor();
        Instruction[] endOldEditMode =
        [
            Instruction.Create(OpCodes.Ldarg_0),
            Instruction.Create(OpCodes.Call, getEditMode),
            Instruction.Create(OpCodes.Brfalse, resume),
            Instruction.Create(OpCodes.Ldarg_0),
            Instruction.Create(OpCodes.Ldnull),
            Instruction.Create(OpCodes.Stfld, editBaseline),
            Instruction.Create(OpCodes.Ldarg_0),
            Instruction.Create(OpCodes.Ldc_I4_0),
            Instruction.Create(OpCodes.Stfld, wasReadOnly),
            Instruction.Create(OpCodes.Ldarg_0),
            Instruction.Create(OpCodes.Ldc_I4_0),
            Instruction.Create(OpCodes.Call, setEditMode),
        ];
        foreach (var instruction in endOldEditMode)
            il.InsertBefore(resume, instruction);

        reset.Body.OptimizeMacros();
    }
}
