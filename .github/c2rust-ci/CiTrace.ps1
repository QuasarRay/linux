function New-CiTrace([string] $Directory, [string] $Kind, [string] $Name) {
    $Directory = [IO.Path]::GetFullPath($Directory)
    [IO.Directory]::CreateDirectory($Directory) | Out-Null
    if (@(Get-ChildItem -LiteralPath $Directory -Force).Count) {
        throw "Evidence directory is already in use: $Directory"
    }

    $Log = Join-Path $Directory 'trace.jsonl'
    $Reservation = [IO.File]::Open($Log, 'CreateNew', 'Write', 'None')
    $Reservation.Dispose()
    $Trace = @{
        Directory = $Directory
        Id = [Guid]::NewGuid().ToString('n')
        Kind = $Kind
        Name = $Name
        Phase = $null
        FailurePhase = $null
        PhaseTimer = $null
        RunTimer = [Diagnostics.Stopwatch]::StartNew()
        Sequence = 0
        Context = [ordered]@{
            repository = $env:GITHUB_REPOSITORY
            sha = $env:GITHUB_SHA
            ref = $env:GITHUB_REF
            run_id = $env:GITHUB_RUN_ID
            run_attempt = $env:GITHUB_RUN_ATTEMPT
            runner_image = $env:ImageVersion
            runner_os = $env:RUNNER_OS
            architecture = [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
            powershell = $PSVersionTable.PSVersion.ToString()
        }
    }
    Write-Host "Evidence [$Name] $Directory"
    Write-CiEvent $Trace 'run_started' $Trace.Context
    return $Trace
}

function Write-CiEvent($Trace, [string] $Event, $Data = @{}) {
    $Trace.Sequence++
    $Entry = [ordered]@{
        schema = 1
        trace_id = $Trace.Id
        sequence = $Trace.Sequence
        timestamp = [DateTimeOffset]::UtcNow.ToString('o')
        event = $Event
        phase = $Trace.Phase
        data = $Data
    }
    $Line = ConvertTo-Json -InputObject $Entry -Depth 20 -Compress
    [IO.File]::AppendAllText((Join-Path $Trace.Directory 'trace.jsonl'), "$Line`n")
}

function Complete-CiPhase($Trace, [string] $Status) {
    if ($Trace.PhaseTimer) {
        $Trace.PhaseTimer.Stop()
        Write-CiEvent $Trace 'phase_finished' @{ status = $Status; duration_ms = $Trace.PhaseTimer.ElapsedMilliseconds }
        $Trace.PhaseTimer = $null
    }
}

function Set-CiPhase($Trace, [string] $Name) {
    Complete-CiPhase $Trace 'passed'
    $Trace.Phase = $Name
    $Trace.PhaseTimer = [Diagnostics.Stopwatch]::StartNew()
    Write-CiEvent $Trace 'phase_started'
    Write-Host "[$($Trace.Name)] $Name"
}

function Write-CiJson([string] $Path, $Value) {
    $Temp = "$Path.$([Guid]::NewGuid().ToString('n')).tmp"
    [IO.File]::WriteAllText($Temp, (ConvertTo-Json -InputObject $Value -Depth 20))
    [IO.File]::Move($Temp, $Path, $true)
}

function Complete-CiTrace($Trace, $Failure) {
    $Status = if ($null -eq $Failure) { 'passed' } else { 'failed' }
    Complete-CiPhase $Trace $Status
    $Trace.RunTimer.Stop()
    $Result = [ordered]@{
        schema = 1
        trace_id = $Trace.Id
        kind = $Trace.Kind
        name = $Trace.Name
        status = $Status
        phase = if ($Failure) { $Trace.FailurePhase ?? $Trace.Phase } else { $Trace.Phase }
        last_phase = $Trace.Phase
        duration_ms = $Trace.RunTimer.ElapsedMilliseconds
        error = if ($Failure) { $Failure.Exception.Message } else { $null }
        context = $Trace.Context
    }
    if ($Failure) {
        $Failure | Out-String | Set-Content -LiteralPath "$($Trace.Directory)/failure.log"
    }
    Write-CiEvent $Trace 'run_finished' $Result
    Write-CiJson (Join-Path $Trace.Directory 'result.json') $Result
}

function Invoke-CiCommand {
    param(
        [Parameter(Mandatory)] $Trace,
        [Parameter(Mandatory)] [string] $Executable,
        [AllowEmptyCollection()] [string[]] $ArgumentList = @(),
        [string] $Log,
        [switch] $AllowFailure
    )
    $PSNativeCommandUseErrorActionPreference = $false
    $Id = $Trace.Sequence + 1
    $Relative = if ($Log) { [IO.Path]::GetRelativePath($Trace.Directory, $Log) } else { $null }
    $Timer = [Diagnostics.Stopwatch]::StartNew()
    $ExitCode = $null
    $ErrorText = $null
    try {
        $Command = Get-Command -Name $Executable -CommandType Application -ErrorAction Stop | Select-Object -First 1
        Write-CiEvent $Trace 'command_started' @{
            id = $Id
            executable = $Command.Source
            arguments = @($ArgumentList)
            directory = (Get-Location).Path
            log = $Relative
        }
        if ($Log) {
            [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($Log))) | Out-Null
            & $Command.Source @ArgumentList *> $Log
        } else {
            & $Command.Source @ArgumentList
        }
        $ExitCode = $LASTEXITCODE
        if ($ExitCode -ne 0 -and -not $AllowFailure) {
            if ($Log -and (Test-Path -LiteralPath $Log -PathType Leaf)) {
                Get-Content -LiteralPath $Log -Tail 40 | ForEach-Object { Write-Host "| $_" }
            }
            $Detail = if ($Relative) { " (log: $Relative)" } else { '' }
            throw "$Executable exited $ExitCode$Detail"
        }
    } catch {
        $ErrorText = $_.Exception.Message
        throw
    } finally {
        $Timer.Stop()
        Write-CiEvent $Trace 'command_finished' @{
            id = $Id
            executable = $Executable
            exit_code = $ExitCode
            status = if ($null -ne $ExitCode -and $ExitCode -eq 0 -and -not $ErrorText) { 'passed' } else { 'failed' }
            duration_ms = $Timer.ElapsedMilliseconds
            log = $Relative
            error = $ErrorText
        }
    }
    if ($AllowFailure) { return $ExitCode }
}

function Open-CiBuildLock([string] $Directory) {
    [IO.Directory]::CreateDirectory($Directory) | Out-Null
    $Path = Join-Path $Directory '.c2rust-build.lock'
    try {
        return [IO.File]::Open($Path, 'OpenOrCreate', 'ReadWrite', 'None')
    } catch [IO.IOException] {
        throw "Could not reserve Kbuild output at $Directory. Another invocation may be using it. $($_.Exception.Message)"
    }
}

function Get-CiQemuTraceOptions($Trace, [string] $Variant, [string] $Tag, [string[]] $Symbols, [string[]] $Additional = @()) {
    if (-not $Symbols) { return }
    $Directory = $Trace.Directory
    $Ranges = @(
        Invoke-CiCommand $Trace nm @('-S', '--defined-only', "$Directory/$Variant.vmlinux") |
            ForEach-Object {
                if ($_ -cmatch '^([a-f0-9]+) ([a-f0-9]+) [tT] (\S+)$' -and
                    ($Matches[3] -cin $Symbols -or $Matches[3] -cin $Additional)) {
                    [ordered]@{
                        symbol = $Matches[3]
                        start = "0x$($Matches[1])"
                        size = [Convert]::ToInt64($Matches[2], 16)
                    }
                }
            }
    )
    $Ranges = @($Ranges | Where-Object size -GT 0 | Sort-Object -Property { $_.symbol } -CaseSensitive)
    $Grouped = @($Ranges | Group-Object -Property { $_.symbol } -CaseSensitive)
    $Unique = @($Grouped | Where-Object Count -EQ 1 | ForEach-Object { $_.Group[0] })
    Write-CiJson "$Directory/$Tag-trace-ranges.json" $Unique
    $Selected = @($Unique | ForEach-Object { $_.symbol })
    $Missing = @($Symbols | Where-Object { $_ -cnotin $Selected })
    if ($Missing.Count) {
        throw "Expected a unique linked code range for ${Variant}: $($Missing -join ', ')"
    }
    if ($Additional) {
        Write-CiEvent $Trace 'isa_helper_ranges' @{
            tag = $Tag; additional = $Additional
            unmapped = @($Additional | Where-Object { $_ -cnotin $Selected })
        }
    }
    $Filter = @($Unique | ForEach-Object { "$($_.start)+0x$($_.size.ToString('x'))" }) -join ','
    return @('-d','in_asm','-dfilter',$Filter,'-D',"$Directory/$Tag-instructions.log")
}

function Write-CiQemuTraceReport($Trace, [string] $Tag) {
    $Directory = $Trace.Directory
    $Raw = "$Directory/$Tag-instructions.log"
    if (Test-Path -LiteralPath $Raw -PathType Leaf) {
        Invoke-CiCommand $Trace python3 @("$PSScriptRoot/collect-evidence.py", 'instructions',
            "$Directory/$Tag-trace-ranges.json", $Raw, "$Directory/$Tag-trace-coverage.json")
    }
}

function Write-CiSummary($Trace) {
    if (Get-Command python3 -CommandType Application -ErrorAction Ignore) {
        $PSNativeCommandUseErrorActionPreference = $true
        & python3 "$PSScriptRoot/report-ci.py" summary $Trace.Directory
    }
}

function Get-CiPinnedTimestamp($Trace, [string] $Root, [string] $Pin) {
    $Committer = Invoke-CiCommand $Trace git @('-C',$Root,'cat-file','commit',$Pin) |
        Select-String -CaseSensitive -Pattern '^committer .* ([0-9]+) [+-][0-9]{4}$' |
        Select-Object -First 1
    if (-not $Committer) { throw "Linux pin $Pin has no committer timestamp" }
    $Epoch = [long]$Committer.Matches[0].Groups[1].Value
    return [DateTimeOffset]::FromUnixTimeSeconds($Epoch).ToString("yyyy-MM-dd'T'HH:mm:ss'Z'")
}
