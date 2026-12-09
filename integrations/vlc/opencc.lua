function descriptor()
    return {
        title = "OpenCC",
        version = "0.1.0",
        shortdesc = "OpenCC subtitles",
        description = "Transcribe the current local media, then load the saved subtitle track.",
        capabilities = {"trigger", "opencc-delivery"}
    }
end

local delivery_job
local path_sep, windows


local function message(text)
    vlc.osd.message(text)
    vlc.msg.info("[OpenCC] " .. text)
end

local function current_media()
    local item = vlc.input.item()
    if not item then return nil end
    local uri = item:uri()
    local path = uri:match("^file://(/.*)$") or uri:match("^file://localhost(/.*)$")
    if not path then return nil end
    path = vlc.strings.decode_uri(path)
    if windows then
        path = path:match("^/([a-zA-Z]:/.*)$")
        if path then path = path:gsub("/", "\\") end
    end
    if not path then return nil end
    local file = vlc.io.open(path, "rb")
    if not file then return nil end
    file:close()
    return path
end

local function quote_json(text)
    return '"' .. text:gsub('[%z\1-\31\\"]', function(ch)
        if ch == '"' or ch == "\\" then return "\\" .. ch end
        return string.format("\\u%04x", ch:byte())
    end) .. '"'
end

local function mk_session(base, prefix)
    for attempt = 1, 20 do
        local id = string.format("%08x%08x%08x%08x", os.time(),
            math.random(0, 0x7fffffff), math.random(0, 0x7fffffff), attempt)
        local directory = base .. path_sep .. (prefix or "") .. id
        if vlc.io.mkdir(directory, "0700") == 0 then return id, directory end
    end
end

local function launch(exe, req)
    if windows then
        if not opencc_launch_request then return false end
        if not req then return opencc_launch_request() end
        local id = req:match("\\([0-9a-f]+)\\request%.json$")
        return id and opencc_launch_request(id)
    end
    local function quote(value) return "'" .. value:gsub("'", "'\\''") .. "'" end
    local args = req and (" --file-host-request " .. quote(req)) or ""
    local status = os.execute(quote(exe) .. args .. " >/dev/null 2>&1 &")
    return status == 0 or status == true
end

local function opencc_root()
    return vlc.config.userdatadir() .. path_sep .. "opencc"
end

local function read_launcher(base)
    local config
    if windows then
        config = vlc.io.open(vlc.config.datadir() .. "\\lua\\extensions\\opencc-launcher.txt", "rb")
    end
    if not config then config = vlc.io.open(base .. path_sep .. "launcher.txt", "rb") end
    if not config then return nil end
    local launcher = config:read("*l")
    config:close()
    return launcher and launcher:gsub("\r$", "")
end

local function transcribe(base, media, pending, direct)
    local launcher = read_launcher(base)
    if not launcher or launcher == "" then return message("Configure the OpenCC launcher first.") end
    local id, directory = mk_session(base)
    if not id then return message("Cannot create the OpenCC request directory.") end
    local request = directory .. path_sep .. "request.json"
    local file = vlc.io.open(request, "wb")
    if not file then return message("Cannot write the OpenCC request.") end
    local written = file:write('{"host":"VLC","sessionId":' .. quote_json(id)
        .. ',"mediaPath":' .. quote_json(media)
        .. (direct and ',"directDelivery":true' or '') .. '}')
    file:flush()
    file:close()
    if not written then return message("Cannot write the OpenCC request.") end
    if direct then
        local item = vlc.playlist.current()
        if item < 0 then return message("Open a local file in VLC first.") end
        delivery_job = {id = id, directory = directory .. path_sep, media = media, item = item}
        message("Opening OpenCC…")
        if not launch(launcher, request) then
            delivery_job = nil
            return message("Cannot open OpenCC for this media.")
        end
        return message("Send to the original VLC window from OpenCC.")
    end
    local state = vlc.io.open(pending, "wb")
    if not state then return message("Cannot save the OpenCC job reference.") end
    local tracked = state:write(id, "\n", media, "\n")
    state:flush()
    state:close()
    if not tracked or not launch(launcher, request) then
        return message("Cannot open OpenCC for this media.")
    end
    message("After saving in OpenCC, select OpenCC subtitles again to load the subtitle track.")
end

local function write_text(path, text)
    local out = vlc.io.open(path, "wb")
    if not out then return false end
    local wrote = out:write(text)
    out:close()
    return wrote
end

local desktop, revision, advertised_at, waiting, opening, desktop_media, checked_at
revision = 0

local function desktop_receiver()
    if desktop then return desktop end
    local base = os.getenv(windows and "LOCALAPPDATA" or "HOME")
    if not base then return end
    if not windows then base = base .. "/Library/Application Support" end
    for _, part in ipairs({"OpenCC", "DesktopDelivery", "VLC"}) do
        base = base .. path_sep .. part
        vlc.io.mkdir(base, "0700")
    end
    local id, directory = mk_session(base, "desktop-")
    if id then desktop = {id = id, directory = directory .. path_sep} end
    return desktop
end

local function acknowledge(id, loaded)
    write_text(desktop.directory .. "receipt-" .. id .. ".json",
        '{"session":' .. quote_json(desktop.id) .. ',"id":' .. quote_json(id)
        .. ',"loaded":' .. tostring(loaded) .. '}')
end

local function change_input(has_input)
    -- Between repetitions VLC may have neither a decoder nor a current
    -- playlist ID. Keep the job until an active input identifies its item.
    if delivery_job then
        if has_input == 1 and vlc.playlist.current() ~= delivery_job.item then
            delivery_job = nil
        else
            delivery_job.selection = nil
        end
    end
    revision = revision + 1
    if waiting then acknowledge(waiting.id, false) end
    waiting, desktop_media, advertised_at, checked_at = nil, nil, nil, nil
    if desktop then vlc.io.unlink(desktop.directory .. "receiver.json") end
end

local function comparable_path(path)
    if not windows then return path end
    if path:sub(1, 4) == "\\\\?\\" then path = path:sub(5) end
    return path:gsub("/", "\\"):lower()
end

local function track_subtitle(input, id, subtitle, expires)
    local previous = {}
    for _, track in ipairs(vlc.var.get_list(input, "spu-es") or {}) do previous[track] = true end
    waiting = {id = id, previous = previous, expires = expires}
    vlc.input.add_subtitle(subtitle, true)
end

local function poll_desktop(media, now)
    if not desktop_receiver() then return end
    local directory = desktop.directory
    local idle = windows and not media and not opening and not vlc.object.input()
    if advertised_at ~= now then
        local origin = delivery_job and ',"origin":' .. quote_json(delivery_job.id) or ''
        write_text(directory .. "receiver.json", '{"session":' .. quote_json(desktop.id)
            .. ',"media":' .. (media and quote_json(media) or "null")
            .. ',"opensMedia":' .. tostring(idle)
            .. ',"canReplaceMedia":' .. tostring(media ~= nil and not opening and not waiting)
            .. ',"revision":"' .. revision .. '"' .. origin .. '}')
        advertised_at = now
    end
    local input = vlc.object.input()
    if opening then
        local job = opening
        if input and media and comparable_path(media) == comparable_path(job.media) and (now + 1) * 1000 < job.expires then
            opening = nil
            track_subtitle(input, job.id, job.subtitle, job.expires)
        elseif (media and vlc.playlist.current() ~= job.previous_item) or (now + 1) * 1000 >= job.expires then
            opening = nil
            acknowledge(job.id, false)
        end
        return
    end
    if waiting and input then
        local selected = vlc.var.get(input, "spu-es")
        local loaded = type(selected) == "number" and selected >= 0 and not waiting.previous[selected]
        if loaded or (now + 1) * 1000 >= waiting.expires then
            acknowledge(waiting.id, loaded)
            waiting = nil
        end
        return
    end
    if delivery_job and delivery_job.selection then return end
    for _, entry in ipairs(vlc.io.readdir(directory) or {}) do
        local id = entry:match("^request%-([a-f0-9]+)%.json$")
        if id and #id == 32 then
            local path = directory .. entry
            local file = vlc.io.open(path, "rb")
            if not file then return end
            local bytes = file:read(8 * 1024 * 1024 + 1)
            file:close()
            vlc.io.unlink(path)
            local request = bytes and #bytes <= 8 * 1024 * 1024 and require("dkjson").decode(bytes)
            local valid = type(request) == "table"
            local new_path = valid and type(request.media) == "string" and request.media or ""
            if windows and new_path:sub(1, 4) == "\\\\?\\" then new_path = new_path:sub(5) end
            local local_path = new_path:sub(1, 1) == "/" or (windows and new_path:match("^[A-Za-z]:[\\/]"))
            local open_media = valid and request.openMedia == true and not request.replaceMedia and idle and local_path
            local replace_media = valid and request.replaceMedia == true and not request.openMedia and local_path and input and media
                and request.expectedMedia == media and comparable_path(new_path) ~= comparable_path(media)
            local same_media = valid and not request.openMedia and not request.replaceMedia
                and media and request.media == media and input
            local change_media = open_media or replace_media
            if not valid or request.id ~= id or request.session ~= desktop.id
                or request.revision ~= tostring(revision) or not (change_media or same_media)
                or type(request.expires) ~= "number" or request.expires <= (now + 1) * 1000
                or request.expires > (now + (change_media and 21 or 7)) * 1000
                or type(request.srt) ~= "string" or request.srt == "" then
                acknowledge(id, false)
                return
            end
            local subtitle = directory .. "result-" .. id .. ".srt"
            if not write_text(subtitle, request.srt) then acknowledge(id, false); return end
            if change_media then
                local source = vlc.io.open(new_path, "rb")
                local previous_item = replace_media and vlc.playlist.current() or nil
                if not source or (open_media and vlc.object.input())
                    or (replace_media and (type(previous_item) ~= "number" or previous_item < 0 or current_media() ~= media)) then
                    if source then source:close() end
                    acknowledge(id, false)
                    return
                end
                source:close()
                opening = {id = id, media = new_path, subtitle = subtitle, expires = request.expires,
                    previous_item = previous_item}
                local ok, count = pcall(vlc.playlist.add, {{path = vlc.strings.make_uri(new_path)}})
                if not ok or count == 0 then opening = nil; acknowledge(id, false) end
            else
                track_subtitle(input, id, subtitle, request.expires)
            end
            return
        end
    end
end

function opencc_poll(_, changed, has_input)
    windows = vlc.config.userdatadir():match("^[A-Za-z]:") ~= nil
    path_sep = windows and "\\" or "/"
    if changed == 1 then change_input(has_input) end
    local now = os.time()
    local job = delivery_job
    if has_input == 0 then
        if not job and (windows or opening) then poll_desktop(nil, now) end
        if job and not job.loaded and vlc.playlist.current() == job.item then
            write_text(job.directory .. "receiver.live", job.id)
            local marker = vlc.io.open(job.directory .. "deliver.txt", "rb")
            if marker then
                local expiry = tonumber(marker:read(32))
                marker:close()
                if expiry and now <= expiry and expiry <= now + 8 and job.resume_expiry ~= expiry then
                    job.resume_expiry = expiry
                    vlc.playlist.gotoitem(job.item)
                end
            end
        end
        return
    end
    if not desktop_media and checked_at ~= now then
        checked_at, desktop_media = now, current_media()
    end
    if desktop_media or opening then poll_desktop(desktop_media, now) end
    if not job then return end
    if desktop_media ~= job.media or vlc.playlist.current() ~= job.item then return end
    write_text(job.directory .. "receiver.live", job.id)
    if job.loaded or waiting then return end

    local input = vlc.object.input()
    if not input or current_media() ~= job.media then return end
    if job.selection then
        if os.time() > job.selection.expires then
            job.selection = nil
        else
            local selected = vlc.var.get(input, "spu-es")
            if type(selected) == "number" and selected >= 0 and selected ~= job.selection.previous then
                job.loaded = write_text(job.directory .. "receipt.txt", job.id)
                if job.loaded then
                    vlc.io.unlink(job.directory .. "deliver.txt")
                    message("OpenCC subtitle track loaded.")
                end
            end
            return
        end
    end

    local delivery = vlc.io.open(job.directory .. "deliver.txt", "rb")
    if not delivery then return end
    local expiry = tonumber(delivery:read(32))
    delivery:close()
    local now = os.time()
    if not expiry or expiry < now or expiry > now + 8 then return end
    local result = job.directory .. "result.srt"
    local saved = vlc.io.open(result, "rb")
    if not saved then return end
    saved:close()
    local previous = vlc.var.get(input, "spu-es")
    job.selection = {previous = previous, expires = expiry}
    vlc.input.add_subtitle(result, true)
end

function trigger(receiver, changed, has_input)
    local direct = receiver == 1
    if direct and changed == 1 then change_input(has_input) end
    windows = vlc.config.userdatadir():match("^[A-Za-z]:") ~= nil
    path_sep = windows and "\\" or "/"
    local base = opencc_root()
    local media
    if not direct or has_input ~= 0 then media = current_media() end
    if not media or media:find("[\r\n]") then
        local launcher = read_launcher(base)
        if not launcher or launcher == "" then return message("Configure the OpenCC launcher first.") end
        if not launch(launcher) then return message("Cannot open OpenCC.") end
        return
    end
    if windows then vlc.io.mkdir(base, "0700") end
    local pending = base .. path_sep .. "pending.txt"
    local state = vlc.io.open(pending, "rb")
    if state then
        local id = state:read("*l")
        local source = state:read("*l")
        state:close()
        if id and #id == 32 and id:match("^%x+$") and source == media then
            local directory = base .. path_sep .. id .. path_sep
            local path = directory .. "result.srt"
            local result = vlc.io.open(path, "rb")
            if result then
                result:close()
                vlc.input.add_subtitle(path, true)
                vlc.io.unlink(pending)
                return message("OpenCC subtitle track loaded.")
            end
            local launcher = read_launcher(base)
            if launcher and launcher ~= "" and launch(launcher, directory .. "request.json") then
                return message("Finish and save this media in the OpenCC window.")
            end
            return message("Cannot reopen the pending OpenCC request.")
        end
    end
    if direct and delivery_job and delivery_job.media == media and not delivery_job.loaded then
        local launcher = read_launcher(base)
        if launcher and launch(launcher, delivery_job.directory .. "request.json") then return end
        return message("Cannot reopen the pending OpenCC request.")
    end
    transcribe(base, media, pending, direct)
end
