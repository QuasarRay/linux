param(
    [Parameter(Mandatory)][string] $LinuxSource,
    [Parameter(Mandatory)][string] $Evidence,
    [hashtable] $Trace,
    [string[]] $Symbols = @()
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$LinuxSource = (Resolve-Path $LinuxSource).Path
$Evidence = (Resolve-Path $Evidence).Path
$Archive = "$Evidence/sysctl-initramfs.cpio.gz"
$Qemu = $env:QEMU_BIN
if (-not $Qemu) { $Qemu = 'qemu-system-x86_64' }
$Timeout = $env:QEMU_TIMEOUT
if (-not $Timeout) { $Timeout = '420' }
$QemuOptions = @()
if ($env:QEMU_BIOS_DIR) { $QemuOptions += @('-L',$env:QEMU_BIOS_DIR) }
if ($env:QEMU_BIOS_ROM) { $QemuOptions += @('-bios',$env:QEMU_BIOS_ROM) }
. "$PSScriptRoot/CiTrace.ps1"

function Invoke-SysctlCommand([string] $Executable, [string[]] $Arguments, [string] $Log) {
    if ($Trace) {
        return Invoke-CiCommand $Trace $Executable $Arguments -Log $Log -AllowFailure
    }
    & $Executable @Arguments *> $Log
    return $LASTEXITCODE
}

$FactsPath = "$Evidence/sysctl-guests.json"
$Facts = [ordered]@{}
foreach ($Variant in @('native','mixed')) {
    $Facts[$Variant] = [ordered]@{
        status = 'pending'
        qemu_exit = $null
        verify_exit = $null
        timeout = $Timeout
        log = "$Variant-sysctl-userspace.ktap"
        verification = "$Variant-sysctl-userspace.json"
    }
}
$Facts | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $FactsPath
$BuildLog = "$Evidence/sysctl-initramfs-build.log"
try {
    $BuildExit = Invoke-SysctlCommand python3 @("$PSScriptRoot/sysctl_guest.py", 'build', $LinuxSource,
        $Archive, "$Evidence/original-sysctl-script.sha256") $BuildLog
    if ($BuildExit -ne 0) { throw "Guest archive build exited $BuildExit. See $BuildLog" }
    "$(Get-FileHash -LiteralPath $Archive | Select-Object -ExpandProperty Hash)  sysctl-initramfs.cpio.gz" |
        Set-Content -LiteralPath "$Evidence/sysctl-initramfs.sha256"
} catch {
    foreach ($Record in $Facts.Values) {
        $Record.status = 'blocked'
        $Record.error = $_.Exception.Message
    }
    $Facts | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $FactsPath
    throw
}
foreach ($Variant in @('native','mixed')) {
    $Guest = @('-machine','accel=tcg','-cpu','max','-nographic','-vga','none','-monitor','none',
        '-nic','none','-m','2048','-smp','2','-kernel',"$Evidence/$Variant.bzImage",'-initrd',$Archive,
        '-no-reboot','-append','console=ttyS0 rdinit=/init kunit.enable=0 sysctl.debug.test_sysctl.boot_int=1')
    $Record = $Facts[$Variant]
    $Record.started_utc = [DateTime]::UtcNow.ToString('o')
    $Record.status = 'failed'
    try {
        $Options = @($QemuOptions)
        $Tag = "$Variant-sysctl-userspace"
        if ($Trace) {
            $Options += @(Get-CiQemuTraceOptions $Trace $Variant $Tag $Symbols)
        }
        $Command = @('--kill-after=5s',$Timeout,$Qemu) + $Options + $Guest
        $Record.qemu_argv = @('timeout') + $Command
        $Log = Join-Path $Evidence $Record.log
        $Record.qemu_exit = Invoke-SysctlCommand timeout $Command $Log
        $VerifyLog = "$Evidence/$Variant-sysctl-userspace.log"
        $Record.verify_exit = Invoke-SysctlCommand python3 @("$PSScriptRoot/sysctl_guest.py",'verify',$Log,
            '--output',(Join-Path $Evidence $Record.verification)) $VerifyLog
        Get-Content -LiteralPath $VerifyLog -Tail 10 | Write-Host
        if ($Trace) { Write-CiQemuTraceReport $Trace $Tag }
        if ($Record.qemu_exit -eq 0 -and $Record.verify_exit -eq 0) {
            $Record.status = 'passed'
        }
    } catch {
        $Record.error = $_.Exception.Message
    } finally {
        $Record.finished_utc = [DateTime]::UtcNow.ToString('o')
        $Facts | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $FactsPath
        if ($Trace) { Write-CiEvent $Trace 'sysctl_guest_outcome' $Record }
    }
}
$Failed = @($Facts.Keys | Where-Object { $Facts[$_].status -ne 'passed' })
if ($Failed.Count) { throw "Original sysctl guests failed ($($Failed -join ', ')). See $FactsPath" }
