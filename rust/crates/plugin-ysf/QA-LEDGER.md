# YSF — QA ledger (Rust, Fase 8 P8 subset)

Clean-room dari `YSF.inc` publik YSF 2.2.1 (Y_Less/kurta999,
diteruskan IllidanS4/IS4; MPL-1.1). Source C++ asli tidak dibaca.
Include yang disertakan (`pawn/YSF.inc`) = deklarasi
enum/const/native/forward dari .inc asli.

| Item | Angka |
|---|---|
| Native .inc asli | 329 terdaftar |
| Terimplementasi | 160 (penuh + state, lihat di bawah) |
| BELUM eksplisit | 169 (terdaftar, return 0) |
| Forward .inc asli | 16; diterbitkan 2 (OnPlayerEnter/LeavePlayerGangZone) |
| Test crate | 4 hijau (ledger, nick/glob/weapon-slot, gangzone tick, file root) |

Penuh: server rules/flags, sync bounds, RCON rename, nickname
chars + IsValidNickName, toggle YSF (tick rate/night vision/
on-server-message/extended netstats/AFK accuracy), recording
directory, mode restart time, chat text replacement flag,
console messages per-player, file/dir root-restricted
(ffind/dfind/frename/dcreate/drename; path absolut/`..` ditolak),
PlayerGangZone penuh (create/destroy/show/hide/flash/pos/inside +
forward enter/leave via tick player_state), pesan terformat `*f`
(7, lewat native core), CallFunctionInScript (forward ke semua
script; script tujuan tidak bisa dipilih ABI), Load/UnLoad
FilterScript (RCON core), IsValidVehicle/IsVehicleOccupied/
GetVehicleModelCount/GetVehicleModelsUsed (native core),
GetGravity (0.008), GetWeaponSlot, class store lokal
(Edit/GetPlayerClass/GetAvailableClasses — hanya class dari YSF;
AddPlayerClass core tidak teramati ABI).

State saja (getter konsisten, efek client BELUM — ABI minor 1
tanpa kirim packet/RPC/sync): gravity/admin per-player,
team/skin/name/fight-style per-player, widescreen, ghost mode,
fake ping, nama server query, disabled keys, ignore packets,
hide/show player/object/vehicle/pickup, sync-data overrides
(SetPlayerSync* + CopyPlayerSyncData), connect mode, object
move speed, vehicle spawn info/color/respawn delay+tick/siren/
dead/been-occupied, chat bubble per-player, timeout, broadcast
toggles, SetMaxPlayers/SetMaxNPCs (tersimpan, tidak mengubah
pool core), SetPlayerVersion, scores/pings toggle.

BELUM (169): getter state core yang tidak diekspos ABI
(textdraw/player textdraw/3D label/menu/pickup/object material+
attached+target/actor/checkpoint+race/world bounds/dialog/
spectate/skill/weather/spawn info/global gangzone/col sphere/
vehicle matrix/cab/last-driver/paintjob/interior/plate),
kirim packet mentah (SendRPC, SendData, SendBulletData,
SendPlayerDeath, BroadcastDeath, SpawnForWorld,
SendPlayerClientGameInit, UpdatePlayerSyncData,
ResetPlayerMarkerForPlayer, AttachPlayerObjectToObject,
SetPickup*), `execute` (shell — ditolak demi keamanan),
pause detection (IsPlayerPaused/GetPlayerPausedTime), ban list
(ClearBanList/IsBanned), GetFilterScriptCount/Name,
GetServerSettings, GetRunningTimers, GetLocalIP, GetPlayerRawIp,
GetNPCCommandLine, GetAvailableClasses untuk class core.
Forward BELUM (14): global gangzone enter/leave, pickup
pickup/stream in/out, pause, stats, weapons, remote RCON packet,
server message, client game init, SCM event, server query info,
system command — butuh event core/client yang tidak ada di ABI.

Batas jujur: belum diuji lawan client/server live (deploy 7778
batch regresi terpisah); semantik return persis untuk kasus
error (mis. getter per-player tanpa set) mengikuti tebakan
terdokumentasi di kode, BELUM TERBUKTI lawan plugin asli.
