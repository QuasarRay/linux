$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$Root = Join-Path $PSScriptRoot '..'
. "$Root/CiTrace.ps1"

function Assert-True([bool] $Condition, [string] $Message) {
    if (-not $Condition) { throw $Message }
}

$Scratch = [IO.Directory]::CreateTempSubdirectory('c2rust-trace-').FullName
try {
    $Directory = Join-Path $Scratch evidence
    $Trace = New-CiTrace $Directory profile smoke
    Set-CiPhase $Trace 'preflight'
    $Output = Invoke-CiCommand $Trace python3 @('-c','print("hello")')
    Assert-True ($Output -ceq 'hello') 'A traced command must preserve stdout'
    Set-CiPhase $Trace 'compile'
    $Log = Join-Path $Directory 'compiler.log'
    $ErrorRecord = $null
    try {
        Invoke-CiCommand $Trace python3 @('-c','import sys; print("compile detail"); sys.exit(7)') -Log $Log
    } catch { $ErrorRecord = $_ }
    Assert-True ($null -ne $ErrorRecord) 'A nonzero subprocess must fail the phase'
    Complete-CiTrace $Trace $ErrorRecord
    $Result = Get-Content -Raw -LiteralPath "$Directory/result.json" | ConvertFrom-Json
    $Events = @(Get-Content -LiteralPath "$Directory/trace.jsonl" | ForEach-Object { ConvertFrom-Json $_ })
    Assert-True ($Result.status -ceq 'failed' -and $Result.phase -ceq 'compile') 'The terminal result must identify the failing phase'
    Assert-True ($Events[0].event -ceq 'run_started' -and $Events[-1].event -ceq 'run_finished') 'A run must bracket its trace'
    $Finish = @($Events | Where-Object { $_.event -ceq 'command_finished' })[-1]
    Assert-True ($Finish.data.exit_code -eq 7 -and $Finish.data.duration_ms -ge 0) 'The trace must retain the actual exit and elapsed time'
    Assert-True ($Finish.data.log -ceq 'compiler.log') 'The trace must have a relocatable log reference'
    Assert-True ((Get-Content -Raw -LiteralPath $Log) -match 'compile detail') 'A failing command must retain its output'

    $Collision = $false
    try { New-CiTrace $Directory profile smoke | Out-Null } catch { $Collision = $true }
    Assert-True $Collision 'A new run cannot reuse an evidence directory'

    $FirstLock = Open-CiBuildLock (Join-Path $Scratch 'build')
    try {
        $Locked = $false
        try { Open-CiBuildLock (Join-Path $Scratch 'build') | Out-Null } catch { $Locked = $true }
        Assert-True $Locked 'Concurrent Kbuild output reuse must be rejected'
    } finally { $FirstLock.Dispose() }
    $SecondLock = Open-CiBuildLock (Join-Path $Scratch 'build')
    $SecondLock.Dispose()

    $RangeTrace = New-CiTrace (Join-Path $Scratch 'ranges') profile 'symbol-ranges'
    $Source = Join-Path $Scratch 'symbols.c'
    @'
int first(void) { return 1; }
int second(void) { return 2; }
int helper(void) { return 3; }
'@ | Set-Content -LiteralPath $Source
    Invoke-CiCommand $RangeTrace cc @('-c',$Source,'-o',"$($RangeTrace.Directory)/native.vmlinux")
    $Options = @(Get-CiQemuTraceOptions $RangeTrace native primary @('first','second') @('helper','optional'))
    $Ranges = @(Get-Content -Raw -LiteralPath "$($RangeTrace.Directory)/primary-trace-ranges.json" | ConvertFrom-Json)
    Assert-True ($Options -ccontains '-dfilter' -and ($Ranges.symbol -join ',') -ceq 'first,helper,second') 'Multiple linked symbols and optional helpers each need their own range'
    Complete-CiTrace $RangeTrace $null
} finally {
    Remove-Item -Recurse -Force -LiteralPath $Scratch
}
'Trace and cache isolation fixtures passed.'
