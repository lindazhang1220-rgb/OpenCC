script_name = "OpenCC"
script_description = "Transcribe a local file and return the timed subtitles to Aegisub"
script_author = "OpenCC"
script_version = "0.1.0"

local lfs = require("aegisub.lfs")
local config = require("opencc_file_host_config")
local windows = package.config:sub(1, 1) == "\\"
local sep = windows and "\\" or "/"

local function fail(message)
    aegisub.dialog.display({{class="label", label=message}}, {"OK"})
    aegisub.cancel()
end

local function launch(executable, request)
    if windows then
        local ffi = require("ffi")
        ffi.cdef([[
            int __stdcall MultiByteToWideChar(unsigned int, unsigned long, const char *, int, wchar_t *, int);
            intptr_t __stdcall ShellExecuteW(void *, const wchar_t *, const wchar_t *, const wchar_t *, const wchar_t *, int);
        ]])
        local kernel, shell = ffi.load("kernel32"), ffi.load("shell32")
        local function wide(value)
            local size = kernel.MultiByteToWideChar(65001, 8, value, -1, nil, 0)
            if size <= 0 then error("Invalid UTF-8 path") end
            local buffer = ffi.new("wchar_t[?]", size)
            if kernel.MultiByteToWideChar(65001, 8, value, -1, buffer, size) ~= size then
                error("Cannot encode the Windows path")
            end
            return buffer
        end
        local args = request and wide('--file-host-request "' .. request .. '"') or nil
        return tonumber(shell.ShellExecuteW(nil, nil, wide(executable), args, nil, 1)) > 32
    end

    local function quote(value)
        return "'" .. value:gsub("'", "'\\''") .. "'"
    end
    local args = request and (" --file-host-request " .. quote(request)) or ""
    local status = os.execute(quote(executable) .. args .. " >/dev/null 2>&1 &")
    return status == true or status == 0
end

local function media_path()
    local p = aegisub.project_properties() or {}
    for _, candidate in ipairs({p.audio_file or "", p.video_file or ""}) do
        if candidate ~= "" then
            local file = io.open(candidate, "rb")
            if file then
                file:close()
                return candidate
            end
        end
    end
end

local function quote_json(text)
    local escaped = text:gsub('[%z\1-\31\\"]', function(char)
        if char == '"' or char == "\\" then return "\\" .. char end
        return string.format("\\u%04x", char:byte())
    end)
    return '"' .. escaped .. '"'
end

local function new_session()
    local directory = aegisub.decode_path("?user") .. sep .. "opencc-file-host"
    lfs.mkdir(directory)
    for attempt = 1, 20 do
        local id = string.format("%08x%08x%08x%08x", os.time(),
            math.random(0, 0x7fffffff), math.random(0, 0x7fffffff), attempt)
        local path = directory .. sep .. id
        if lfs.mkdir(path) then return id, path end
    end
    fail("OpenCC could not create an Aegisub session directory.")
end

local function start()
    local media = media_path()
    local receiver = (aegisub.project_properties() or {}).opencc_receiver
    if not media then
        local called, started = pcall(launch, config.executable)
        if not called or not started then fail("Could not start OpenCC. Check the installed OpenCC path.") end
        return
    end
    if not receiver or receiver == "" then fail("Wait for Aegisub to finish loading the media, then open OpenCC again.") end
    local id, directory = new_session()
    local request = directory .. sep .. "request.json"
    local file = io.open(request, "wb")
    if not file then fail("OpenCC could not write the host request.") end
    local written = file:write('{"host":"Aegisub","sessionId":' .. quote_json(id)
        .. ',"mediaPath":' .. quote_json(media) .. ',"receiverId":' .. quote_json(receiver) .. '}')
    local closed = file:close()
    if not written or not closed then fail("OpenCC could not save the host request.") end
    local called, started = pcall(launch, config.executable, request)
    if not called or not started then fail("Could not start OpenCC. Check the installed OpenCC path.") end
    aegisub.set_status_text("OpenCC opened. Use Send to host in OpenCC to add subtitles.")
end

aegisub.register_macro("OpenCC/OpenCC", "Open OpenCC to transcribe audio or video", start)
