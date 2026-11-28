using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;
public sealed class HostConflictException(string message):InvalidOperationException(message);

// Local port only: the shared product owns its window and transport.
public interface IOpenCcHostPort
{
    void OpenUi(SeSession session);
    void SessionClosed(string sessionId);
    void ReportError(string message);
}

public sealed record SeCue(string Id, JsonObject Paragraph, string OriginalText, bool IsReferenceOnly,
    string? OriginalStartTime, string? OriginalEndTime);
public sealed record SeContext(string SessionId, string DocumentId, long DocumentGeneration,
    string DocumentRevision, string? MediaPath, string? AudioTrack, string? SubtitleFileName,
    string Format, string? Header, IReadOnlyList<SeCue> Cues, IReadOnlyList<int> SelectedIndices, bool IsEmpty, long VideoOffsetMs,string MetadataRevision,string FormatTypeId,bool CanCreateNew,bool CanTranslate,bool CanCreateNewWindow=false,bool CanAutoApply=false,HostUiPresentation? Presentation=null,bool CanCreateCurrentDocument=false,string? CurrentDocumentUnavailableReason=null,bool CanAutoTranslate=false);
public sealed record TranslationEdit(int Index, string SourceText, string TranslatedText);
public sealed record ApplyCommand(string SessionId, string DocumentId, long DocumentGeneration,
    string DocumentRevision, string? MediaPath, string InputIdentity, string TimeBase, string OperationId, string ResultDigest,
    string Mode, JsonArray? GeneratedParagraphs, IReadOnlyList<TranslationEdit>? Translations,string? Scope=null,int? ProcessingAudioOrdinal=null,bool AutomaticTranslation=false);
public sealed record ApplyReceipt(string OperationId, string Status, string? BeforeRevision,
    string? AfterRevision, string? Message, string? Undo, bool Saved,string? DestinationDocumentId=null,string? DestinationRevision=null,bool SaveAsRequired=false,string? SuggestedFileName=null,string? AfterDocumentId=null);
public sealed record UndoCommand(string SessionId,string DocumentId,string DocumentRevision,
    string OperationId,string TargetOperationId);

