#include "CommonCommandFlags.h"
#include "MenuRegistry.h"
#include "ModuleConstants.h"
#include "Project.h"
#include "ProjectFileManager.h"
#include "ProjectHistory.h"
#include "Track.h"
#include "UndoManager.h"

#include <rapidjson/document.h>
#include <rapidjson/stringbuffer.h>
#include <rapidjson/writer.h>
#include <wx/filename.h>
#include <wx/msgdlg.h>
#include <wx/timer.h>
#ifdef _WIN32
#include <wx/msw/registry.h>
#endif
#include <wx/utils.h>

#include <algorithm>
#include <array>
#include <chrono>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iomanip>
#include <map>
#include <memory>
#include <random>
#include <set>
#include <sstream>
#include <string_view>

namespace {
namespace fs = std::filesystem;
using rapidjson::Document;
using rapidjson::Value;

constexpr std::array<std::string_view, 7> Stems{
   "lead_vocals", "backing_vocals", "guitar", "bass", "drums", "piano", "other"
};

fs::path Root()
{
#ifdef _WIN32
   const auto* profile = _wgetenv(L"LOCALAPPDATA");
   return profile ? fs::path(profile) / "OpenCC/StemDelivery/Audacity" : fs::path{};
#else
   const auto* profile = std::getenv("HOME");
   return profile ? fs::path(profile) / "Library/Application Support/OpenCC/StemDelivery/Audacity" : fs::path{};
#endif
}

void OnOpenCC(const CommandContext&)
{
   long process = 0;
#ifdef _WIN32
   wxRegKey installation(wxRegKey::HKCU, L"Software\\OpenCC\\Plugin", wxRegKey::WOW64ViewMode_64);
   wxString root;
   if (installation.QueryValue(L"InstallRoot", root)) {
      const auto executable = wxFileName(root + L"\\ui", L"OpenCC.exe").GetFullPath();
      if (wxFileName::FileExists(executable)) {
         const wxChar* arguments[] = {executable.wc_str(), nullptr};
         process = wxExecute(arguments, wxEXEC_ASYNC);
      }
   }
#elif defined(__APPLE__)
   const auto app = wxGetHomeDir() + "/Applications/OpenCC.app";
   if (wxFileName::DirExists(app)) {
      const wxChar* arguments[] = {wxT("/usr/bin/open"), wxT("-a"), app.wc_str(), nullptr};
      process = wxExecute(arguments, wxEXEC_ASYNC);
   }
#endif
   if (process <= 0)
      wxMessageBox(XO("OpenCC could not be opened. Check that OpenCC is installed.").Translation(),
         wxT("OpenCC"), wxOK | wxICON_ERROR);
}

MenuRegistry::AttachedItem openccCommand{
   MenuRegistry::Command(wxT("OpenCC"), XXO("OpenCC"), OnOpenCC, AlwaysEnabledFlag),
   wxT("Tools/Other")
};

std::string NewId()
{
   std::random_device random;
   std::ostringstream out;
   for (int i = 0; i < 16; ++i)
      out << std::hex << std::setw(2) << std::setfill('0') << (random() & 255);
   return out.str();
}

bool HexId(std::string_view id, size_t size)
{
   return id.size() == size && id.find_first_not_of("0123456789abcdef") == std::string_view::npos;
}

const Value& At(const Value& object, const char* name)
{
   static const Value missing;
   if (object.IsObject()) {
      auto member = object.FindMember(name);
      if (member != object.MemberEnd())
         return member->value;
   }
   return missing;
}

std::string Text(const Value& object, const char* name)
{
   const auto& value = At(object, name);
   return value.IsString() ? std::string(value.GetString(), value.GetStringLength()) : std::string{};
}

Document Read(const fs::path& path)
{
   Document result;
   std::array<char, 16385> buffer{};
   std::ifstream file(path, std::ios::binary);
   file.read(buffer.data(), buffer.size());
   const auto bytes = file.gcount();
   if (bytes > 0 && static_cast<size_t>(bytes) < buffer.size())
      result.Parse(buffer.data(), bytes);
   return result;
}

using Fields = std::initializer_list<std::pair<const char*, std::string>>;
void Publish(const fs::path& path, const Fields& fields)
{
   rapidjson::StringBuffer buffer;
   rapidjson::Writer<rapidjson::StringBuffer> writer(buffer);
   writer.StartObject();
   for (const auto& [name, value] : fields) {
      writer.Key(name);
      writer.String(value.data(), static_cast<rapidjson::SizeType>(value.size()));
   }
   writer.EndObject();

   auto staged = path;
   staged += ".tmp";
   std::ofstream file(staged, std::ios::binary | std::ios::trunc);
   file.write(buffer.GetString(), buffer.GetSize());
   file.close();
   if (file)
      fs::rename(staged, path);
}

wxString NativePath(const fs::path& path)
{
#ifdef _WIN32
   return wxString(path.c_str());
#else
   return wxString::FromUTF8(path.c_str());
#endif
}

struct ProjectTarget {
   std::string id{NewId()};
   std::string revision{NewId()};
   std::string title;
   unsigned state{};
   size_t count{};
   std::weak_ptr<AudacityProject> project;
};

class Receiver final : public wxTimer {
public:
   void Notify() override
   {
      if (mRoot.empty() || mReceiving)
         return;
      mReceiving = true;
      try {
         Refresh();
         for (const auto& entry : fs::directory_iterator(mRoot / "requests"))
            if (Receive(entry))
               break;
      }
      catch (const std::exception&) {
         // A directory can disappear during a concurrent cancellation.
         // The next heartbeat refreshes the live project list.
      }
      mReceiving = false;
   }

   void Close()
   {
      Stop();
      std::error_code error;
      for (const auto& [number, target] : mProjects)
         fs::remove(Marker(target), error);
      mProjects.clear();
   }

private:
   fs::path Marker(const ProjectTarget& target) const
   {
      return mRoot / "receivers" / (target.id + ".json");
   }

   void Refresh()
   {
      fs::create_directories(mRoot / "receivers");
      fs::create_directories(mRoot / "requests");
      std::set<int> active;
      for (const auto& project : AllProjects{}) {
         const auto number = project->GetProjectNumber();
         active.insert(number);
         auto& target = mProjects[number];
         const auto title = project->GetProjectName().ToUTF8();
         target.title = title.length() ? std::string(title.data(), title.length()) : "Untitled";
         target.title += " (" + std::to_string(number + 1) + ")";
         const auto state = UndoManager::Get(*project).GetCurrentState();
         const auto count = TrackList::Get(*project).Size();
         if (target.state != state || target.count != count)
            target.revision = NewId();
         target.state = state;
         target.count = count;
         target.project = project;
         Publish(Marker(target), {
            {"schema", "opencc.stems.receiver.v1"}, {"host", "Audacity"}, {"id", target.id},
            {"session", mSession}, {"revision", target.revision}, {"title", target.title},
         });
      }
      for (auto item = mProjects.begin(); item != mProjects.end();) {
         if (active.count(item->first)) {
            ++item;
            continue;
         }
         std::error_code error;
         fs::remove(Marker(item->second), error);
         item = mProjects.erase(item);
      }
   }

   static bool Import(AudacityProject& project, const fs::path& folder, const Value& request)
   {
      const auto& tracks = At(request, "tracks");
      const auto& offset = At(At(request, "source"), "startMs");
      if (!tracks.IsArray() || tracks.Size() < 2 || tracks.Size() > Stems.size() || !offset.IsUint64())
         return false;

      std::ostringstream list;
      std::set<std::string> unique;
      for (const auto& track : tracks.GetArray()) {
         const auto id = Text(track, "id");
         if (std::find(Stems.begin(), Stems.end(), id) == Stems.end() || !unique.insert(id).second)
            return false;
         const auto wav = id + ".wav";
         const auto file = folder / wav;
         if (Text(track, "file") != wav || !fs::is_regular_file(fs::symlink_status(file)))
            return false;
         const auto start = offset.GetUint64();
         list << "file \"" << wav << "\" offset " << start / 1000 << '.'
              << std::setw(3) << std::setfill('0') << start % 1000 << '\n';
      }
      if (!unique.count("other"))
         return false;
      const auto lof = folder / "Import.lof";
      std::ofstream file(lof, std::ios::binary | std::ios::trunc);
      file << list.str();
      file.close();
      if (!file)
         return false;

      const auto before = TrackList::Get(project).Size();
      const auto state = UndoManager::Get(project).GetCurrentState();
      // The LOF importer recurses through normal Audacity imports; its outer
      // ProjectFileManager::Import returns false even on a successful import.
      ProjectFileManager::Get(project).Import(NativePath(lof), false);
      const auto after = TrackList::Get(project).Size();
      if (after == before + tracks.Size())
         return true;
      if (after != before)
         ProjectHistory::Get(project).SetStateTo(state);
      return false;
   }

   bool Receive(const fs::directory_entry& entry)
   {
      const auto& folder = entry.path();
      const auto operation = folder.filename().string();
      if (!HexId(operation, 64) || !fs::is_directory(entry.symlink_status()))
         return false;
      const auto queued = folder / "request.json";
      const auto request = Read(queued);
      const auto& target = At(request, "target");
      const auto id = Text(target, "id");
      const auto rev = Text(target, "revision");
      if (Text(request, "schema") != "opencc.stems.request.v1" || Text(request, "operation") != operation
          || Text(target, "host") != "Audacity" || Text(target, "session") != mSession || !HexId(id, 32))
         return false;
      std::error_code error;
      fs::rename(queued, folder / "applying.json", error);
      if (error)
         return false;
      const auto& expiry = At(request, "expiresAtMs");
      const auto now = std::chrono::time_point_cast<std::chrono::milliseconds>(
         std::chrono::system_clock::now()).time_since_epoch().count();
      std::string status = "targetChanged";
      for (const auto& [number, open] : mProjects) {
         if (open.id != id || open.revision != rev || !expiry.IsUint64() || expiry.GetUint64() <= static_cast<uint64_t>(now))
            continue;
         if (auto project = open.project.lock()) {
            try {
               status = Import(*project, folder, request) ? "applied" : "rejected";
            }
            catch (const std::exception&) {
               status = "rejected";
            }
         }
         break;
      }
      Publish(folder / "receipt.json", {
         {"schema", "opencc.stems.receipt.v1"}, {"host", "Audacity"}, {"operation", operation},
         {"id", id}, {"session", mSession}, {"revision", rev}, {"status", status},
      });
      for (auto stem : Stems)
         fs::remove(folder / (std::string(stem) + ".wav"), error);
      fs::remove(folder / "Import.lof", error);
      return true;
   }

   fs::path mRoot{Root()};
   std::string mSession{NewId()};
   std::map<int, ProjectTarget> mProjects;
   bool mReceiving{};
};

std::unique_ptr<Receiver> receiver;
}

DEFINE_VERSION_CHECK
extern "C" DLL_API int ModuleDispatch(ModuleDispatchTypes type)
{
   if (type == AppInitialized && !receiver) {
      receiver = std::make_unique<Receiver>();
      receiver->Start(1200);
   }
   else if ((type == AppQuiting || type == ModuleTerminate) && receiver) {
      receiver->Close();
      receiver.reset();
   }
   return 1;
}
