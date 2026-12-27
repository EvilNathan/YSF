//! YSF 2.2.1 (Y_Less/kurta999, diteruskan IllidanS4/IS4) subset
//! ditulis ulang Rust (Fase 8), clean-room dari `YSF.inc` publik
//! (329 native + 16 forward). Source C++ plugin asli tidak dibaca.
//!
//! YSF asli bekerja dengan memory-editing + hooking binary SA-MP.
//! ABI plugin v1 (minor 1) hanya memberi: registrasi native,
//! `call_forward`, `call_core_native` (tanpa out-param),
//! `player_state` (posisi/VW/interior/kamera), timer, config.
//! Karena itu subset ini tiga tingkat, eksplisit:
//!
//! 1. **Penuh**: state server yang memang milik plugin (server
//!    rules, sync bounds, RCON rename, nickname chars, toggle YSF,
//!    recording dir, AFK accuracy, tick rate), file/dir
//!    root-restricted (ffind/dfind/frename/dcreate/drename),
//!    PlayerGangZone penuh + forward enter/leave dari tick
//!    (`player_state`), pesan terformat `*f` lewat native core,
//!    `CallFunctionInScript` lewat forward, Load/UnLoadFilterScript
//!    lewat RCON core, `IsValidVehicle`/`IsVehicleOccupied`/
//!    `GetVehicleModelCount`/`GetVehicleModelsUsed` lewat native
//!    core, `GetWeaponSlot`, `IsValidNickName`, class store lokal
//!    (Edit/GetPlayerClass/GetAvailableClasses — hanya class yang
//!    diedit lewat YSF; AddPlayerClass core tidak teramati ABI).
//! 2. **State saja** (tersimpan + getter konsisten, efek ke client
//!    BELUM karena ABI tanpa kirim packet/RPC/sync): gravity
//!    per-player, admin, team/skin/name/fight-style per-player,
//!    widescreen, ghost mode, fake ping, nama server query,
//!    disabled keys, ignore packets, hide/show player/object/
//!    vehicle/pickup, sync-data overrides, connect mode, object
//!    move speed, vehicle spawn info/color/respawn/siren/dead/
//!    occupied, chat bubble per-player, timeout, broadcast toggles.
//! 3. **BELUM** (terdaftar, return 0): semua getter state core yang
//!    tidak diekspos ABI (textdraw/3D label/menu/pickup/object
//!    material/actor/checkpoint/dialog/spectate/skill/weather/
//!    spawn info global gangzone/col sphere), kirim packet mentah
//!    (SendRPC/SendData/SendBulletData/SendPlayerDeath/
//!    BroadcastDeath/SpawnForWorld/SendPlayerClientGameInit/
//!    UpdatePlayerSyncData), `execute` (shell — ditolak demi
//!    keamanan, bukan sekadar belum), pause detection, ban list,
//!    filter script count/name, GetServerSettings, GetRunningTimers,
//!    GetLocalIP, GetPlayerRawIp, vehicle matrix/cab/last driver/
//!    paintjob/interior/plate. Forward yang butuh event core/client
//!    (pause/stats/weapons/RCON packet/server message/client game
//!    init/SCM event/server query/system command/pickup stream/
//!    global gangzone) tidak diterbitkan; hanya
//!    OnPlayerEnter/LeavePlayerGangZone yang jalan (tick polling).
//!
//! Deviasi aman: file/dir dibatasi root kerja server (path absolut
//! dan `..` keluar root ditolak), sama pola plugin-filemanager.

pub mod natives;

use natives::NATIVES;
use samp_plugin_sdk::{export_plugin, ForwardTarget, Host, NativeCall, Plugin, Value};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

pub use natives::FORWARDS as FORWARD_NAMES;

/// Native yang diimplementasikan (tingkat 1+2 di atas). Sisanya
/// BELUM: terdaftar, mengembalikan 0. Daftar ini sumber hitungan
/// QA-LEDGER.md; test menjaga tidak ada nama asing/duplikat.
pub const IMPLEMENTED: &[&str] = &[
    // file/dir
    "ffind",
    "dfind",
    "frename",
    "dcreate",
    "drename",
    // server state
    "SetModeRestartTime",
    "GetModeRestartTime",
    "SetMaxPlayers",
    "SetMaxNPCs",
    "LoadFilterScript",
    "UnLoadFilterScript",
    "AddServerRule",
    "SetServerRule",
    "IsValidServerRule",
    "SetServerRuleFlags",
    "GetServerRuleFlags",
    "ToggleChatTextReplacement",
    "ChatTextReplacementToggled",
    "GetSyncBounds",
    "SetSyncBounds",
    "GetRCONCommandName",
    "ChangeRCONCommandName",
    "CallFunctionInScript",
    "EnableConsoleMSGsForPlayer",
    "DisableConsoleMSGsForPlayer",
    "HasPlayerConsoleMessages",
    "YSF_SetTickRate",
    "YSF_GetTickRate",
    "YSF_EnableNightVisionFix",
    "YSF_IsNightVisionFixEnabled",
    "YSF_ToggleOnServerMessage",
    "YSF_IsOnServerMessageEnabled",
    "YSF_SetExtendedNetStatsEnabled",
    "YSF_IsExtendedNetStatsEnabled",
    "YSF_SetAFKAccuracy",
    "YSF_GetAFKAccuracy",
    "SetRecordingDirectory",
    "GetRecordingDirectory",
    "IsValidNickName",
    "AllowNickNameCharacter",
    "IsNickNameCharacterAllowed",
    "GetAvailableClasses",
    "GetPlayerClass",
    "EditPlayerClass",
    "SetTimeoutTime",
    "SetExclusiveBroadcast",
    "BroadcastToPlayer",
    "ToggleCloseConnectionFix",
    "ToggleInvalidSkinProtection",
    "ToggleCreateVehicleModelCheck",
    // player state / per-player view
    "SetPlayerGravity",
    "GetPlayerGravity",
    "SetPlayerAdmin",
    "SetPlayerTeamForPlayer",
    "GetPlayerTeamForPlayer",
    "SetPlayerSkinForPlayer",
    "GetPlayerSkinForPlayer",
    "SetPlayerNameForPlayer",
    "GetPlayerNameForPlayer",
    "SetPlayerFightStyleForPlayer",
    "GetPlayerFightStyleForPlayer",
    "TogglePlayerWidescreen",
    "IsPlayerWidescreenToggled",
    "ShowPlayerForPlayer",
    "HidePlayerForPlayer",
    "AddPlayerForPlayer",
    "RemovePlayerForPlayer",
    "SetPlayerChatBubbleForPlayer",
    "SetPlayerVersion",
    "SetPlayerDisabledKeysSync",
    "GetPlayerDisabledKeysSync",
    "IgnorePacketsFromPlayer",
    "ArePacketsIgnoredFromPlayer",
    "TogglePlayerGhostMode",
    "GetPlayerGhostMode",
    "SetPlayerSyncKeys",
    "SetPlayerSyncPos",
    "SetPlayerSyncVelocity",
    "SetPlayerSyncRotationQuat",
    "SetPlayerSyncCameraFrontVector",
    "SetPlayerSyncCameraPos",
    "SetPlayerSyncCameraMode",
    "SetPlayerSyncWeapon",
    "GetPlayerSyncWeapon",
    "SetPlayerSyncWeaponState",
    "SetPlayerSyncSpecialAction",
    "SetPlayerSyncHealth",
    "SetPlayerSyncArmour",
    "SetPlayerSyncVehicleId",
    "SetPlayerSyncVehicleSeat",
    "SetPlayerSyncVehiclePosition",
    "SetPlayerSyncVehicleVelocity",
    "SetPlayerSyncVehicleRotQuat",
    "SetPlayerSyncVehicleHealth",
    "SetPlayerSyncTrainSpeed",
    "CopyPlayerSyncData",
    "SetPlayerConnectMode",
    "GetPlayerConnectMode",
    "TogglePlayerScoresPingsUpdate",
    "TogglePlayerFakePing",
    "SetPlayerFakePing",
    "SetPlayerNameInServerQuery",
    "GetPlayerNameInServerQuery",
    "ResetPlayerNameInServerQuery",
    // object / pickup visibility + move speed state
    "HideObjectForPlayer",
    "ShowObjectForPlayer",
    "HideNewObjectsForPlayer",
    "IsObjectHiddenForPlayer",
    "NewObjectsHiddenForPlayer",
    "SetObjectMoveSpeed",
    "GetObjectMoveSpeed",
    "SetPlayerObjectMoveSpeed",
    "GetPlayerObjectMoveSpeed",
    "ShowPickupForPlayer",
    "HidePickupForPlayer",
    // vehicle state
    "GetVehicleSpawnInfo",
    "SetVehicleSpawnInfo",
    "GetVehicleColor",
    "SetVehicleRespawnDelay",
    "GetVehicleRespawnDelay",
    "SetVehicleOccupiedTick",
    "GetVehicleOccupiedTick",
    "SetVehicleRespawnTick",
    "GetVehicleRespawnTick",
    "HasVehicleBeenOccupied",
    "SetVehicleBeenOccupied",
    "IsVehicleOccupied",
    "IsVehicleDead",
    "SetVehicleDead",
    "SetVehicleParamsSirenState",
    "ToggleVehicleSirenEnabled",
    "IsVehicleSirenEnabled",
    "GetVehicleModelCount",
    "GetVehicleModelsUsed",
    "HideVehicle",
    "ShowVehicle",
    "IsVehicleHidden",
    // player gangzone (penuh)
    "CreatePlayerGangZone",
    "PlayerGangZoneDestroy",
    "PlayerGangZoneShow",
    "PlayerGangZoneHide",
    "PlayerGangZoneFlash",
    "PlayerGangZoneStopFlash",
    "IsValidPlayerGangZone",
    "IsPlayerInPlayerGangZone",
    "IsPlayerGangZoneVisible",
    "PlayerGangZoneGetColor",
    "PlayerGangZoneGetFlashColor",
    "IsPlayerGangZoneFlashing",
    "PlayerGangZoneGetPos",
    // formatted + misc core
    "SendClientMessagef",
    "SendClientMessageToAllf",
    "GameTextForPlayerf",
    "GameTextForAllf",
    "SendPlayerMessageToPlayerf",
    "SendPlayerMessageToAllf",
    "SendRconCommandf",
    "IsValidVehicle",
    "GetGravity",
    "GetWeaponSlot",
];

#[derive(Clone, Default)]
struct ClassInfo {
    team: i32,
    model: i32,
    pos: [f32; 4],
    weapons: [(i32, i32); 3],
}

#[derive(Clone)]
struct PlayerZone {
    min: [f32; 2],
    max: [f32; 2],
    visible: bool,
    color: i32,
    flashing: bool,
    flash_color: i32,
    inside: bool,
}

#[derive(Clone, Default)]
struct VehicleState {
    spawn: Option<([f32; 4], i32, i32, i32)>, // pos+angle, model, color1, color2
    respawn_delay: i32,
    occupied_tick: i32,
    respawn_tick: i32,
    been_occupied: bool,
    dead: bool,
    siren_state: i32,
    siren_enabled: bool,
    hidden: bool,
}

#[derive(Default)]
pub struct Engine {
    root: PathBuf,
    mode_restart_time: f32,
    max_players_set: i32,
    max_npcs_set: i32,
    rules: HashMap<String, (String, i32)>,
    chat_replacement: bool,
    sync_bounds: [f32; 4],
    rcon_names: HashMap<String, String>,
    console_msgs: HashMap<i32, i32>,
    tick_rate: i32,
    night_vision_fix: bool,
    on_server_message: bool,
    extended_net_stats: bool,
    afk_accuracy: i32,
    recording_dir: String,
    nick_chars: HashMap<i32, bool>,
    classes: HashMap<i32, ClassInfo>,
    gravity: f32,
    player_gravity: HashMap<i32, f32>,
    player_admin: HashMap<i32, bool>,
    // per-player view: (viewer, subject) -> value
    team_for: HashMap<(i32, i32), i32>,
    skin_for: HashMap<(i32, i32), i32>,
    name_for: HashMap<(i32, i32), String>,
    fight_for: HashMap<(i32, i32), i32>,
    widescreen: HashMap<i32, bool>,
    hidden_players: HashMap<(i32, i32), bool>,
    chat_bubble: HashMap<(i32, i32), (String, i32, f32, i32)>,
    player_version: HashMap<i32, String>,
    disabled_keys: HashMap<i32, (i32, i32, i32)>,
    ignore_packets: HashMap<(i32, i32), bool>,
    ghost: HashMap<i32, bool>,
    sync_overrides: HashMap<i32, HashMap<&'static str, Vec<i32>>>,
    connect_mode: HashMap<i32, i32>,
    scores_pings: HashMap<i32, bool>,
    fake_ping: HashMap<i32, (bool, i32)>,
    query_name: HashMap<i32, String>,
    hidden_objects: HashMap<(i32, i32), bool>,
    hide_new_objects: HashMap<i32, bool>,
    object_move_speed: HashMap<i32, f32>,
    player_object_move_speed: HashMap<(i32, i32), f32>,
    hidden_pickups: HashMap<(i32, i32), bool>,
    vehicles: HashMap<i32, VehicleState>,
    zones: HashMap<(i32, i32), PlayerZone>,
    next_zone: HashMap<i32, i32>,
    timeout_ms: HashMap<i32, i32>,
    exclusive_broadcast: i32,
    broadcast_to: HashMap<i32, bool>,
    toggles: HashMap<&'static str, bool>,
}

impl Engine {
    pub fn new() -> Self {
        Engine {
            root: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            mode_restart_time: 12.0,
            sync_bounds: [0.0, 0.0, 0.0, 0.0],
            tick_rate: 5,
            afk_accuracy: 1000,
            recording_dir: "npcmodes/recordings".to_string(),
            gravity: 0.008,
            ..Default::default()
        }
    }

    fn resolve(&self, path: &str) -> Option<PathBuf> {
        if path.is_empty() || path.contains('\0') {
            return None;
        }
        let p = Path::new(path);
        if p.is_absolute() {
            return None;
        }
        let mut out = self.root.clone();
        for c in p.components() {
            match c {
                Component::Normal(s) => out.push(s),
                Component::CurDir => {}
                _ => return None,
            }
        }
        Some(out)
    }

    /// ffind/dfind: cari entri ke-`idx` yang cocok glob `pattern`
    /// (boleh `dir/*.ext`); kembalikan nama + idx berikutnya.
    pub fn find_entry(&self, pattern: &str, idx: i32, dirs_only: bool) -> Option<(String, i32)> {
        let (dir_part, glob) = match pattern.rfind('/') {
            Some(pos) => (&pattern[..pos], &pattern[pos + 1..]),
            None => ("", pattern),
        };
        let dir = if dir_part.is_empty() {
            self.root.clone()
        } else {
            self.resolve(dir_part)?
        };
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .ok()?
            .filter_map(|e| e.ok())
            .filter(|e| {
                let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
                is_dir == dirs_only && glob_match(glob, &e.file_name().to_string_lossy())
            })
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        let i = idx.max(0) as usize;
        names.get(i).map(|n| (n.clone(), idx.max(0) + 1))
    }

    pub fn nick_char_allowed(&self, ch: i32) -> bool {
        if let Some(v) = self.nick_chars.get(&ch) {
            return *v;
        }
        matches!(ch as u8 as char, 'A'..='Z' | 'a'..='z' | '0'..='9' | '[' | ']' | '(' | ')' | '$' | '@' | '.' | '_' | '=')
            && (0..128).contains(&ch)
    }

    pub fn valid_nick(&self, name: &str) -> bool {
        (3..=24).contains(&name.chars().count())
            && name.chars().all(|c| self.nick_char_allowed(c as i32))
    }

    /// Tick: deteksi masuk/keluar PlayerGangZone. `pos` = lookup
    /// posisi player dari host. Kembalikan event (forward, player, zone).
    pub fn tick_zones(
        &mut self,
        pos: &dyn Fn(i32) -> Option<(f32, f32)>,
    ) -> Vec<(&'static str, i32, i32)> {
        let mut events = Vec::new();
        let keys: Vec<(i32, i32)> = self.zones.keys().copied().collect();
        for (player, zone_id) in keys {
            let Some((x, y)) = pos(player) else { continue };
            let zone = self.zones.get_mut(&(player, zone_id)).expect("zone ada");
            let inside =
                x >= zone.min[0] && x <= zone.max[0] && y >= zone.min[1] && y <= zone.max[1];
            if inside != zone.inside {
                zone.inside = inside;
                events.push((
                    if inside {
                        "OnPlayerEnterPlayerGangZone"
                    } else {
                        "OnPlayerLeavePlayerGangZone"
                    },
                    player,
                    zone_id,
                ));
            }
        }
        events
    }
}

pub fn glob_match(pattern: &str, text: &str) -> bool {
    // Glob sederhana * dan ? (iteratif dua penunjuk).
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti, mut star, mut mark) = (0usize, 0usize, None::<usize>, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

pub fn weapon_slot(weapon: i32) -> i32 {
    match weapon {
        0 | 1 => 0,
        2..=9 => 1,
        22..=24 => 2,
        25..=27 => 3,
        28 | 29 | 32 => 4,
        30 | 31 => 5,
        33 | 34 => 6,
        35..=38 => 7,
        16..=18 | 39 => 8,
        41..=43 => 9,
        10..=15 => 10,
        46 => 11,
        40 => 12,
        _ => -1,
    }
}

/// Format gaya Pawn: %d %i %x %X %f %.Nf %s %c %% (+ lebar/0-pad
/// sederhana). Argumen variadic dibaca mulai indeks `start`.
pub fn pawn_format(call: &NativeCall, fmt: &str, start: usize) -> String {
    let mut out = String::new();
    let chars: Vec<char> = fmt.chars().collect();
    let mut i = 0;
    let mut arg = start;
    while i < chars.len() {
        if chars[i] != '%' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        i += 1;
        if i >= chars.len() {
            break;
        }
        if chars[i] == '%' {
            out.push('%');
            i += 1;
            continue;
        }
        let mut spec = String::new();
        while i < chars.len()
            && (chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == '-' || chars[i] == '+')
        {
            spec.push(chars[i]);
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        let conv = chars[i];
        i += 1;
        match conv {
            'd' | 'i' => out.push_str(&format!(
                "{:>width$}",
                call.cell(arg),
                width = spec.parse().unwrap_or(0)
            )),
            'x' => out.push_str(&format!("{:x}", call.cell(arg))),
            'X' => out.push_str(&format!("{:X}", call.cell(arg))),
            'f' => {
                let prec: usize = spec.trim_start_matches('.').parse().unwrap_or(6);
                out.push_str(&format!("{:.*}", prec, call.float(arg)));
            }
            's' => out.push_str(&call.string(arg)),
            'c' => out.push(char::from_u32(call.cell(arg) as u32).unwrap_or('\0')),
            _ => {
                out.push('%');
                out.push(conv);
                continue;
            }
        }
        arg += 1;
    }
    out
}

#[derive(Default)]
pub struct YsfPlugin {
    engine: Arc<Mutex<Engine>>,
}

impl Plugin for YsfPlugin {
    fn name(&self) -> &'static str {
        "YSF"
    }
    fn version(&self) -> &'static str {
        "2.2.1"
    }
    fn capabilities(&self) -> u64 {
        samp_plugin_sdk::abi::CAP_TICK | samp_plugin_sdk::abi::CAP_FORWARD
    }
    fn on_load(&mut self, host: &Host) -> Result<(), String> {
        self.engine = Arc::new(Mutex::new(Engine::new()));
        for (name, sig) in NATIVES {
            let engine = Arc::clone(&self.engine);
            let name_owned = (*name).to_string();
            host.register_native(name, sig, move |call: &mut NativeCall| {
                dispatch(&engine, &name_owned, call)
            })
            .map_err(|e| format!("register {name} gagal: {e}"))?;
        }
        Ok(())
    }
    fn on_tick(&mut self, host: &Host, _dt_ms: u32) {
        let events = {
            let mut e = self.engine.lock().expect("ysf lock");
            let host = *host;
            e.tick_zones(&|player| host.player_state(player).map(|s| (s.x, s.y)))
        };
        for (name, player, zone) in events {
            let _ = host.call_forward(
                ForwardTarget::All,
                name,
                "ii",
                &[Value::Cell(player), Value::Cell(zone)],
            );
        }
    }
}

fn fb(v: f32) -> i32 {
    v.to_bits() as i32
}

fn core(host: &Host, name: &str, sig: &str, args: &[Value]) -> i32 {
    host.call_core_native(name, sig, args).unwrap_or(0)
}

fn dispatch(engine: &Arc<Mutex<Engine>>, name: &str, call: &mut NativeCall) -> i32 {
    if !IMPLEMENTED.contains(&name) {
        return 0; // BELUM eksplisit (lihat header modul + QA-LEDGER)
    }
    let host = call.host();
    let mut e = engine.lock().expect("ysf lock");
    let a = call.cell(0);
    let b = call.cell(1);
    match name {
        // ---- file/dir ----
        "ffind" | "dfind" => {
            let idx = call.ref_value(2);
            match e.find_entry(&call.string(0), idx, name == "dfind") {
                Some((found, next)) => {
                    call.write_string(1, &found);
                    call.write_ref(2, next);
                    1
                }
                None => 0,
            }
        }
        "frename" | "drename" => {
            let (Some(from), Some(to)) = (e.resolve(&call.string(0)), e.resolve(&call.string(1)))
            else {
                return 0;
            };
            i32::from(std::fs::rename(from, to).is_ok())
        }
        "dcreate" => match e.resolve(&call.string(0)) {
            Some(p) => i32::from(std::fs::create_dir_all(p).is_ok()),
            None => 0,
        },
        // ---- server state ----
        "SetModeRestartTime" => {
            e.mode_restart_time = call.float(0);
            1
        }
        "GetModeRestartTime" => fb(e.mode_restart_time),
        "SetMaxPlayers" => {
            e.max_players_set = a;
            1
        }
        "SetMaxNPCs" => {
            e.max_npcs_set = a;
            1
        }
        "LoadFilterScript" => core(
            &host,
            "SendRconCommand",
            "s",
            &[Value::Str(format!("loadfs {}", call.string(0)))],
        ),
        "UnLoadFilterScript" => core(
            &host,
            "SendRconCommand",
            "s",
            &[Value::Str(format!("unloadfs {}", call.string(0)))],
        ),
        "AddServerRule" => {
            e.rules
                .insert(call.string(0), (call.string(1), call.cell(2)));
            1
        }
        "SetServerRule" => {
            let key = call.string(0);
            let flags = e.rules.get(&key).map(|r| r.1).unwrap_or(4);
            e.rules.insert(key, (call.string(1), flags));
            1
        }
        "IsValidServerRule" => i32::from(e.rules.contains_key(&call.string(0))),
        "SetServerRuleFlags" => match e.rules.get_mut(&call.string(0)) {
            Some(r) => {
                r.1 = call.cell(1);
                1
            }
            None => 0,
        },
        "GetServerRuleFlags" => e.rules.get(&call.string(0)).map(|r| r.1).unwrap_or(0),
        "ToggleChatTextReplacement" => {
            e.chat_replacement = a != 0;
            1
        }
        "ChatTextReplacementToggled" => i32::from(e.chat_replacement),
        "GetSyncBounds" => {
            for i in 0..4 {
                call.write_ref(i, fb(e.sync_bounds[i]));
            }
            1
        }
        "SetSyncBounds" => {
            for i in 0..4 {
                e.sync_bounds[i] = call.float(i);
            }
            1
        }
        "GetRCONCommandName" => {
            let orig = call.string(0);
            let changed = e.rcon_names.get(&orig).cloned().unwrap_or(orig);
            call.write_string(1, &changed);
            1
        }
        "ChangeRCONCommandName" => {
            e.rcon_names.insert(call.string(0), call.string(1));
            1
        }
        "CallFunctionInScript" => {
            // Script tujuan tidak bisa dipilih lewat ABI: forward ke
            // semua script (filterscript dulu, lalu gamemode).
            let format = call.string(2);
            let mut args = Vec::new();
            let mut sig = String::new();
            for (i, ch) in format.chars().enumerate() {
                match ch {
                    'i' | 'd' => {
                        sig.push('i');
                        args.push(Value::Cell(call.cell(3 + i)));
                    }
                    'f' => {
                        sig.push('f');
                        args.push(Value::Float(call.float(3 + i)));
                    }
                    's' => {
                        sig.push('s');
                        args.push(Value::Str(call.string(3 + i)));
                    }
                    _ => {}
                }
            }
            host.call_forward(ForwardTarget::All, &call.string(1), &sig, &args)
                .unwrap_or(0)
        }
        "EnableConsoleMSGsForPlayer" => {
            e.console_msgs.insert(a, b);
            1
        }
        "DisableConsoleMSGsForPlayer" => i32::from(e.console_msgs.remove(&a).is_some()),
        "HasPlayerConsoleMessages" => match e.console_msgs.get(&a) {
            Some(color) => {
                call.write_ref(1, *color);
                1
            }
            None => 0,
        },
        "YSF_SetTickRate" => {
            e.tick_rate = a.max(0);
            1
        }
        "YSF_GetTickRate" => e.tick_rate,
        "YSF_EnableNightVisionFix" => {
            e.night_vision_fix = a != 0;
            1
        }
        "YSF_IsNightVisionFixEnabled" => i32::from(e.night_vision_fix),
        "YSF_ToggleOnServerMessage" => {
            e.on_server_message = a != 0;
            1
        }
        "YSF_IsOnServerMessageEnabled" => i32::from(e.on_server_message),
        "YSF_SetExtendedNetStatsEnabled" => {
            e.extended_net_stats = a != 0;
            1
        }
        "YSF_IsExtendedNetStatsEnabled" => i32::from(e.extended_net_stats),
        "YSF_SetAFKAccuracy" => {
            e.afk_accuracy = a.max(0);
            1
        }
        "YSF_GetAFKAccuracy" => e.afk_accuracy,
        "SetRecordingDirectory" => {
            e.recording_dir = call.string(0);
            1
        }
        "GetRecordingDirectory" => {
            call.write_string(0, &e.recording_dir.clone());
            1
        }
        "IsValidNickName" => i32::from(e.valid_nick(&call.string(0))),
        "AllowNickNameCharacter" => {
            e.nick_chars.insert(a, b != 0);
            1
        }
        "IsNickNameCharacterAllowed" => i32::from(e.nick_char_allowed(a)),
        "GetAvailableClasses" => e.classes.len() as i32,
        "EditPlayerClass" => {
            e.classes.insert(
                a,
                ClassInfo {
                    team: b,
                    model: call.cell(2),
                    pos: [call.float(3), call.float(4), call.float(5), call.float(6)],
                    weapons: [
                        (call.cell(7), call.cell(8)),
                        (call.cell(9), call.cell(10)),
                        (call.cell(11), call.cell(12)),
                    ],
                },
            );
            1
        }
        "GetPlayerClass" => match e.classes.get(&a).cloned() {
            Some(c) => {
                call.write_ref(1, c.team);
                call.write_ref(2, c.model);
                for i in 0..4 {
                    call.write_ref(3 + i, fb(c.pos[i]));
                }
                for i in 0..3 {
                    call.write_ref(7 + i * 2, c.weapons[i].0);
                    call.write_ref(8 + i * 2, c.weapons[i].1);
                }
                1
            }
            None => 0,
        },
        "SetTimeoutTime" => {
            e.timeout_ms.insert(a, b);
            1
        }
        "SetExclusiveBroadcast" => {
            e.exclusive_broadcast = a;
            1
        }
        "BroadcastToPlayer" => {
            e.broadcast_to.insert(a, b != 0);
            1
        }
        "ToggleCloseConnectionFix" => {
            e.toggles.insert("close_connection_fix", a != 0);
            1
        }
        "ToggleInvalidSkinProtection" => {
            e.toggles.insert("invalid_skin_protection", a != 0);
            1
        }
        "ToggleCreateVehicleModelCheck" => {
            e.toggles.insert("create_vehicle_model_check", a != 0);
            1
        }
        // ---- player state ----
        "SetPlayerGravity" => {
            e.player_gravity.insert(a, call.float(1));
            1
        }
        "GetPlayerGravity" => fb(e.player_gravity.get(&a).copied().unwrap_or(e.gravity)),
        "SetPlayerAdmin" => {
            e.player_admin.insert(a, b != 0);
            1
        }
        "SetPlayerTeamForPlayer" => {
            e.team_for.insert((a, b), call.cell(2));
            1
        }
        "GetPlayerTeamForPlayer" => e.team_for.get(&(a, b)).copied().unwrap_or(-1),
        "SetPlayerSkinForPlayer" => {
            e.skin_for.insert((a, b), call.cell(2));
            1
        }
        "GetPlayerSkinForPlayer" => e.skin_for.get(&(a, b)).copied().unwrap_or(0),
        "SetPlayerNameForPlayer" => {
            e.name_for.insert((a, b), call.string(2));
            1
        }
        "GetPlayerNameForPlayer" => {
            let n = e.name_for.get(&(a, b)).cloned().unwrap_or_default();
            call.write_string(2, &n);
            i32::from(!n.is_empty())
        }
        "SetPlayerFightStyleForPlayer" => {
            e.fight_for.insert((a, b), call.cell(2));
            1
        }
        "GetPlayerFightStyleForPlayer" => e.fight_for.get(&(a, b)).copied().unwrap_or(4),
        "TogglePlayerWidescreen" => {
            e.widescreen.insert(a, b != 0);
            1
        }
        "IsPlayerWidescreenToggled" => i32::from(e.widescreen.get(&a).copied().unwrap_or(false)),
        "ShowPlayerForPlayer" | "AddPlayerForPlayer" => {
            e.hidden_players.insert((a, b), false);
            1
        }
        "HidePlayerForPlayer" | "RemovePlayerForPlayer" => {
            e.hidden_players.insert((a, b), true);
            1
        }
        "SetPlayerChatBubbleForPlayer" => {
            e.chat_bubble.insert(
                (a, b),
                (call.string(2), call.cell(3), call.float(4), call.cell(5)),
            );
            1
        }
        "SetPlayerVersion" => {
            e.player_version.insert(a, call.string(1));
            1
        }
        "SetPlayerDisabledKeysSync" => {
            e.disabled_keys.insert(a, (b, call.cell(2), call.cell(3)));
            1
        }
        "GetPlayerDisabledKeysSync" => {
            let (keys, updown, leftright) = e.disabled_keys.get(&a).copied().unwrap_or((0, 0, 0));
            call.write_ref(1, keys);
            call.write_ref(2, updown);
            call.write_ref(3, leftright);
            1
        }
        "IgnorePacketsFromPlayer" => {
            e.ignore_packets.insert((a, b), call.cell(2) != 0);
            1
        }
        "ArePacketsIgnoredFromPlayer" => {
            i32::from(e.ignore_packets.get(&(a, b)).copied().unwrap_or(false))
        }
        "TogglePlayerGhostMode" => {
            e.ghost.insert(a, b != 0);
            1
        }
        "GetPlayerGhostMode" => i32::from(e.ghost.get(&a).copied().unwrap_or(false)),
        "GetPlayerSyncWeapon" => e
            .sync_overrides
            .get(&a)
            .and_then(|m| m.get("weapon"))
            .and_then(|v| v.first().copied())
            .unwrap_or(0),
        "CopyPlayerSyncData" => match e.sync_overrides.get(&a).cloned() {
            Some(data) => {
                e.sync_overrides.insert(b, data);
                1
            }
            None => 0,
        },
        "SetPlayerConnectMode" => {
            e.connect_mode.insert(a, b);
            1
        }
        "GetPlayerConnectMode" => e
            .connect_mode
            .get(&a)
            .copied()
            .unwrap_or(if host.player_state(a).is_some() { 8 } else { 0 }),
        "TogglePlayerScoresPingsUpdate" => {
            e.scores_pings.insert(a, b != 0);
            1
        }
        "TogglePlayerFakePing" => {
            let entry = e.fake_ping.entry(a).or_insert((false, 0));
            entry.0 = b != 0;
            1
        }
        "SetPlayerFakePing" => {
            let entry = e.fake_ping.entry(a).or_insert((false, 0));
            entry.1 = b;
            1
        }
        "SetPlayerNameInServerQuery" => {
            e.query_name.insert(a, call.string(1));
            1
        }
        "GetPlayerNameInServerQuery" => {
            let n = e.query_name.get(&a).cloned().unwrap_or_default();
            call.write_string(1, &n);
            i32::from(!n.is_empty())
        }
        "ResetPlayerNameInServerQuery" => i32::from(e.query_name.remove(&a).is_some()),
        // ---- object/pickup state ----
        "HideObjectForPlayer" => {
            e.hidden_objects.insert((a, b), true);
            1
        }
        "ShowObjectForPlayer" => {
            e.hidden_objects.insert((a, b), false);
            1
        }
        "HideNewObjectsForPlayer" => {
            e.hide_new_objects.insert(a, b != 0);
            1
        }
        "IsObjectHiddenForPlayer" => i32::from(
            e.hidden_objects
                .get(&(a, b))
                .copied()
                .unwrap_or_else(|| e.hide_new_objects.get(&a).copied().unwrap_or(false)),
        ),
        "NewObjectsHiddenForPlayer" => {
            i32::from(e.hide_new_objects.get(&a).copied().unwrap_or(false))
        }
        "SetObjectMoveSpeed" => {
            e.object_move_speed.insert(a, call.float(1));
            1
        }
        "GetObjectMoveSpeed" => fb(e.object_move_speed.get(&a).copied().unwrap_or(0.0)),
        "SetPlayerObjectMoveSpeed" => {
            e.player_object_move_speed.insert((a, b), call.float(2));
            1
        }
        "GetPlayerObjectMoveSpeed" => fb(e
            .player_object_move_speed
            .get(&(a, b))
            .copied()
            .unwrap_or(0.0)),
        "ShowPickupForPlayer" => {
            e.hidden_pickups.insert((a, b), false);
            1
        }
        "HidePickupForPlayer" => {
            e.hidden_pickups.insert((a, b), true);
            1
        }
        // ---- vehicle state ----
        "SetVehicleSpawnInfo" => {
            let v = e.vehicles.entry(a).or_default();
            v.spawn = Some((
                [call.float(2), call.float(3), call.float(4), call.float(5)],
                b,
                call.cell(6),
                call.cell(7),
            ));
            1
        }
        "GetVehicleSpawnInfo" => match e.vehicles.get(&a).and_then(|v| v.spawn) {
            Some((pos, _model, c1, c2)) => {
                for i in 0..4 {
                    call.write_ref(1 + i, fb(pos[i]));
                }
                call.write_ref(5, c1);
                call.write_ref(6, c2);
                1
            }
            None => 0,
        },
        "GetVehicleColor" => match e.vehicles.get(&a).and_then(|v| v.spawn) {
            Some((_pos, _model, c1, c2)) => {
                call.write_ref(1, c1);
                call.write_ref(2, c2);
                1
            }
            None => 0,
        },
        "SetVehicleRespawnDelay" => {
            e.vehicles.entry(a).or_default().respawn_delay = b;
            1
        }
        "GetVehicleRespawnDelay" => e.vehicles.get(&a).map(|v| v.respawn_delay).unwrap_or(0),
        "SetVehicleOccupiedTick" => {
            e.vehicles.entry(a).or_default().occupied_tick = b;
            1
        }
        "GetVehicleOccupiedTick" => e.vehicles.get(&a).map(|v| v.occupied_tick).unwrap_or(0),
        "SetVehicleRespawnTick" => {
            e.vehicles.entry(a).or_default().respawn_tick = b;
            1
        }
        "GetVehicleRespawnTick" => e.vehicles.get(&a).map(|v| v.respawn_tick).unwrap_or(0),
        "HasVehicleBeenOccupied" => {
            i32::from(e.vehicles.get(&a).map(|v| v.been_occupied).unwrap_or(false))
        }
        "SetVehicleBeenOccupied" => {
            e.vehicles.entry(a).or_default().been_occupied = b != 0;
            1
        }
        "IsVehicleOccupied" => {
            let max = host.max_players().max(1000) as i32;
            let mut occupied = 0;
            for player in 0..max {
                if core(&host, "GetPlayerVehicleID", "i", &[Value::Cell(player)]) == a && a != 0 {
                    occupied = 1;
                    break;
                }
            }
            if occupied == 1 {
                e.vehicles.entry(a).or_default().been_occupied = true;
            }
            occupied
        }
        "IsVehicleDead" => i32::from(e.vehicles.get(&a).map(|v| v.dead).unwrap_or(false)),
        "SetVehicleDead" => {
            e.vehicles.entry(a).or_default().dead = b != 0;
            1
        }
        "SetVehicleParamsSirenState" => {
            e.vehicles.entry(a).or_default().siren_state = b;
            1
        }
        "ToggleVehicleSirenEnabled" => {
            e.vehicles.entry(a).or_default().siren_enabled = b != 0;
            1
        }
        "IsVehicleSirenEnabled" => {
            i32::from(e.vehicles.get(&a).map(|v| v.siren_enabled).unwrap_or(false))
        }
        "GetVehicleModelCount" => {
            let mut count = 0;
            for vehicle in 1..=2000 {
                if core(&host, "GetVehicleModel", "i", &[Value::Cell(vehicle)]) == a {
                    count += 1;
                }
            }
            count
        }
        "GetVehicleModelsUsed" => {
            let mut models = std::collections::HashSet::new();
            for vehicle in 1..=2000 {
                let model = core(&host, "GetVehicleModel", "i", &[Value::Cell(vehicle)]);
                if model != 0 {
                    models.insert(model);
                }
            }
            models.len() as i32
        }
        "HideVehicle" => {
            e.vehicles.entry(a).or_default().hidden = true;
            1
        }
        "ShowVehicle" => {
            e.vehicles.entry(a).or_default().hidden = false;
            1
        }
        "IsVehicleHidden" => i32::from(e.vehicles.get(&a).map(|v| v.hidden).unwrap_or(false)),
        // ---- player gangzone ----
        "CreatePlayerGangZone" => {
            let id = e.next_zone.entry(a).or_insert(0);
            *id += 1;
            let zone_id = *id;
            e.zones.insert(
                (a, zone_id),
                PlayerZone {
                    min: [
                        call.float(1).min(call.float(3)),
                        call.float(2).min(call.float(4)),
                    ],
                    max: [
                        call.float(1).max(call.float(3)),
                        call.float(2).max(call.float(4)),
                    ],
                    visible: false,
                    color: 0,
                    flashing: false,
                    flash_color: 0,
                    inside: false,
                },
            );
            zone_id
        }
        "PlayerGangZoneDestroy" => i32::from(e.zones.remove(&(a, b)).is_some()),
        "PlayerGangZoneShow" => match e.zones.get_mut(&(a, b)) {
            Some(z) => {
                z.visible = true;
                z.color = call.cell(2);
                1
            }
            None => 0,
        },
        "PlayerGangZoneHide" => match e.zones.get_mut(&(a, b)) {
            Some(z) => {
                z.visible = false;
                1
            }
            None => 0,
        },
        "PlayerGangZoneFlash" => match e.zones.get_mut(&(a, b)) {
            Some(z) => {
                z.flashing = true;
                z.flash_color = call.cell(2);
                1
            }
            None => 0,
        },
        "PlayerGangZoneStopFlash" => match e.zones.get_mut(&(a, b)) {
            Some(z) => {
                z.flashing = false;
                1
            }
            None => 0,
        },
        "IsValidPlayerGangZone" => i32::from(e.zones.contains_key(&(a, b))),
        "IsPlayerInPlayerGangZone" => match (e.zones.get(&(a, b)), host.player_state(a)) {
            (Some(z), Some(s)) => {
                i32::from(s.x >= z.min[0] && s.x <= z.max[0] && s.y >= z.min[1] && s.y <= z.max[1])
            }
            _ => 0,
        },
        "IsPlayerGangZoneVisible" => {
            i32::from(e.zones.get(&(a, b)).map(|z| z.visible).unwrap_or(false))
        }
        "PlayerGangZoneGetColor" => e.zones.get(&(a, b)).map(|z| z.color).unwrap_or(0),
        "PlayerGangZoneGetFlashColor" => e.zones.get(&(a, b)).map(|z| z.flash_color).unwrap_or(0),
        "IsPlayerGangZoneFlashing" => {
            i32::from(e.zones.get(&(a, b)).map(|z| z.flashing).unwrap_or(false))
        }
        "PlayerGangZoneGetPos" => match e.zones.get(&(a, b)) {
            Some(z) => {
                call.write_ref(2, fb(z.min[0]));
                call.write_ref(3, fb(z.min[1]));
                call.write_ref(4, fb(z.max[0]));
                call.write_ref(5, fb(z.max[1]));
                1
            }
            None => 0,
        },
        // ---- formatted messages ----
        "SendClientMessagef" => {
            let text = pawn_format(call, &call.string(2), 3);
            core(
                &host,
                "SendClientMessage",
                "iis",
                &[Value::Cell(a), Value::Cell(b), Value::Str(text)],
            )
        }
        "SendClientMessageToAllf" => {
            let text = pawn_format(call, &call.string(1), 2);
            core(
                &host,
                "SendClientMessageToAll",
                "is",
                &[Value::Cell(a), Value::Str(text)],
            )
        }
        "GameTextForPlayerf" => {
            let text = pawn_format(call, &call.string(3), 4);
            core(
                &host,
                "GameTextForPlayer",
                "isii",
                &[
                    Value::Cell(a),
                    Value::Str(text),
                    Value::Cell(b),
                    Value::Cell(call.cell(2)),
                ],
            )
        }
        "GameTextForAllf" => {
            let text = pawn_format(call, &call.string(2), 3);
            core(
                &host,
                "GameTextForAll",
                "sii",
                &[Value::Str(text), Value::Cell(a), Value::Cell(b)],
            )
        }
        "SendPlayerMessageToPlayerf" => {
            let text = pawn_format(call, &call.string(2), 3);
            core(
                &host,
                "SendPlayerMessageToPlayer",
                "iis",
                &[Value::Cell(a), Value::Cell(b), Value::Str(text)],
            )
        }
        "SendPlayerMessageToAllf" => {
            let text = pawn_format(call, &call.string(1), 2);
            core(
                &host,
                "SendPlayerMessageToAll",
                "is",
                &[Value::Cell(a), Value::Str(text)],
            )
        }
        "SendRconCommandf" => {
            let text = pawn_format(call, &call.string(0), 1);
            core(&host, "SendRconCommand", "s", &[Value::Str(text)])
        }
        "IsValidVehicle" => core(&host, "IsValidVehicle", "i", &[Value::Cell(a)]),
        "GetGravity" => fb(e.gravity),
        "GetWeaponSlot" => weapon_slot(a),
        // SetPlayerSync* : simpan override mentah (state saja).
        _ if name.starts_with("SetPlayerSync") => {
            let key: &'static str = match name {
                "SetPlayerSyncWeapon" => "weapon",
                "SetPlayerSyncKeys" => "keys",
                "SetPlayerSyncPos" => "pos",
                "SetPlayerSyncVelocity" => "velocity",
                "SetPlayerSyncHealth" => "health",
                "SetPlayerSyncArmour" => "armour",
                _ => "other",
            };
            let values: Vec<i32> = (1..call.arg_count()).map(|i| call.cell(i)).collect();
            e.sync_overrides.entry(a).or_default().insert(key, values);
            1
        }
        _ => 0,
    }
}

export_plugin!(YsfPlugin);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ledger_329_native_16_forward() {
        assert_eq!(NATIVES.len(), 329);
        assert_eq!(natives::FORWARDS.len(), 16);
        let mut seen = std::collections::HashSet::new();
        for name in IMPLEMENTED {
            assert!(NATIVES.iter().any(|(n, _)| n == name), "{name} asing");
            assert!(seen.insert(name), "{name} duplikat");
        }
        // Mayoritas terimplementasi (state+penuh); sisa BELUM eksplisit.
        assert!(
            IMPLEMENTED.len() >= 140,
            "implemented={}",
            IMPLEMENTED.len()
        );
    }

    #[test]
    fn nick_glob_weapon_slot() {
        let e = Engine::new();
        assert!(e.valid_nick("Farhan_99"));
        assert!(!e.valid_nick("ab"));
        assert!(!e.valid_nick("nama spasi"));
        assert!(glob_match("*.pwn", "gamemode.pwn"));
        assert!(!glob_match("*.pwn", "gamemode.amx"));
        assert!(glob_match("a?c", "abc"));
        assert_eq!(weapon_slot(24), 2);
        assert_eq!(weapon_slot(31), 5);
        assert_eq!(weapon_slot(46), 11);
        assert_eq!(weapon_slot(999), -1);
    }

    #[test]
    fn player_gangzone_tick_enter_leave() {
        let mut e = Engine::new();
        e.zones.insert(
            (7, 1),
            PlayerZone {
                min: [0.0, 0.0],
                max: [10.0, 10.0],
                visible: true,
                color: 1,
                flashing: false,
                flash_color: 0,
                inside: false,
            },
        );
        let inside = e.tick_zones(&|_| Some((5.0, 5.0)));
        assert_eq!(inside, vec![("OnPlayerEnterPlayerGangZone", 7, 1)]);
        assert!(e.tick_zones(&|_| Some((5.0, 5.0))).is_empty());
        let outside = e.tick_zones(&|_| Some((50.0, 5.0)));
        assert_eq!(outside, vec![("OnPlayerLeavePlayerGangZone", 7, 1)]);
    }

    #[test]
    fn file_find_root_restricted() {
        let dir = std::env::temp_dir().join(format!("ysf-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("a.pwn"), b"x").unwrap();
        std::fs::write(dir.join("b.amx"), b"x").unwrap();
        let mut e = Engine::new();
        e.root = dir.clone();
        assert_eq!(e.find_entry("*.pwn", 0, false), Some(("a.pwn".into(), 1)));
        assert_eq!(e.find_entry("*", 0, true), Some(("sub".into(), 1)));
        assert!(e.resolve("../keluar").is_none());
        assert!(e.resolve("/etc/passwd").is_none());
        std::fs::remove_dir_all(dir).ok();
    }
}
