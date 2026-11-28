# Launches GTA VI (Xbox Series X) on victory-altracing with real in-engine title
# ray-traced GI and reflections (VICTORY_BVH_BUILDER=1, ambient stand-ins off),
# matching the verified RTX 4070 SUPER (12 GB) native 1440p configuration.
#
# Examples:
#   .\scripts\play-altracing.ps1 -Exe 'D:\MyDump\game_scarlett_master.exe'
#   .\scripts\play-altracing.ps1 -Exe 'D:\MyDump\game_scarlett_master.exe' -Dlss performance
#   .\scripts\play-altracing.ps1 -Exe 'D:\MyDump\game_scarlett_master.exe' -More @{ VICTORY_LATE_WAIT = '0' }
param(
    [Parameter(Mandatory)][string]$Exe,
    [ValidateSet('diag', 'release')][string]$Build = 'release',
    [ValidateSet('off', 'dlaa', 'quality', 'balanced', 'performance')][string]$Dlss = 'off',
    [ValidateRange(1, 1000)][int]$Fps = 30,
    [hashtable]$More = @{}
)

$rt = [ordered]@{
    VICTORY_BVH_BUILDER        = '1'
    VICTORY_AMBIENT            = '0'
    VICTORY_AMBIENT_AIR        = '0'
    VICTORY_AMBIENT_SPECULAR   = '0'
    VICTORY_PIPELINE_LOWEST    = '0'
    VICTORY_PIPELINE_WORKERS   = '10'
    VICTORY_TEXTURE_POOL       = '0'
    VICTORY_LEVELS_ON_DEMAND   = '1'
    VICTORY_RIPE_BLOCKS        = '0'
    VICTORY_TEXTURE_CATCHUP    = '1'
    VICTORY_TEXTURE_STAGE_MS   = '250'
    VICTORY_TEXTURE_STAGE_MB   = '384'
    VICTORY_CARD_BUFFERS_MB    = '1024'
    VICTORY_WC_NO_BACK         = '0'
    VICTORY_TEXTURE_NO_WAIT    = '0'
    VICTORY_TEXTURE_GUARD      = '1'
    VICTORY_INDIRECT_BATCH     = '1'
    VICTORY_INDIRECT_WINDOW    = '0'
    VICTORY_LATE_WAIT          = '2'
    VICTORY_NATIVE_1440P       = '1'
    VICTORY_EARLY_DEPTH        = '1'
    VICTORY_LEAVE_OUT          = '02384a60fda6f2d0,731a39171b568298'
}
foreach ($k in $More.Keys) {
    $rt[$k] = [string]$More[$k]
}

# Pass -NoFrameGenReady so DLSS Performance keeps VRAM lean on 12 GB GPUs alongside RT.
& "$PSScriptRoot\play-foxhound.ps1" -Exe $Exe -Build $Build -Res '1440' -Dlss $Dlss -Fps $Fps -NoFrameGenReady -More $rt
