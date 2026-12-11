#requires -Version 7.4
[CmdletBinding()]
param([string] $PackageRoot = (Join-Path $PSScriptRoot '../../..'))

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$Root = (Resolve-Path $PackageRoot).ProviderPath
$Scratch = [IO.Directory]::CreateTempSubdirectory('publisher-test-').FullName
$Origin = Join-Path $Scratch 'origin'
$Package = Join-Path $Scratch 'package'
$Failures = [Collections.Generic.List[string]]::new()
$ScriptSource = Get-Content -Raw -LiteralPath (Join-Path $Root 'Publish-LinuxC2RustCI.ps1')
$Saved = @{}
$FixtureEnv = '^GIT_(CONFIG.*|ALLOW_PROTOCOL|AUTHOR_NAME|AUTHOR_EMAIL|COMMITTER_NAME|COMMITTER_EMAIL)$'
foreach ($Item in (Get-ChildItem Env: | Where-Object Name -Match $FixtureEnv)) {
    $Saved[$Item.Name] = $Item.Value
    Remove-Item -LiteralPath "Env:$($Item.Name)"
}
$env:GIT_ALLOW_PROTOCOL = 'file'
$env:GIT_AUTHOR_NAME = $env:GIT_COMMITTER_NAME = 'fixture'
$env:GIT_AUTHOR_EMAIL = $env:GIT_COMMITTER_EMAIL = 'fixture@example.invalid'

function Save-Fixture([string] $Message) {
    git -C $Origin add --all
    git -C $Origin commit --quiet -m $Message
}
function Check-Preview([string] $Name, [string] $Expected, [switch] $Reject) {
    $Failed = $false
    try { $Output = (& $Publisher -PackageRoot $Package 6>&1 3>&1 | Out-String) }
    catch { $Failed = $true; $Output = $_.Exception.Message }
    if ($Failed -ne $Reject.IsPresent -or $Output -notmatch $Expected) {
        $Failures.Add("$Name (rejected=$Failed): $Output")
    } else { Write-Host "PASS $Name" }
}
try {
    git init --quiet --template= -b c2rust-v7.3.8 $Origin
    git -C $Origin commit --quiet --allow-empty -m pin
    $Pin = git -C $Origin rev-parse HEAD
    $LocalSource = $ScriptSource.Replace('https://github.com/QuasarRay/linux.git',
        ([uri]::new($Origin, [UriKind]::Absolute)).AbsoluteUri).Replace('5c986616994475d0e5f56f22dfddd2fadcd2c07b', $Pin)
    $Publisher = [ScriptBlock]::Create($LocalSource)
    [void][IO.Directory]::CreateDirectory($Package)
    $Inventory = Get-Content -LiteralPath (Join-Path $Root 'github-files.sha256')
    foreach ($Line in $Inventory) {
        if ($Line -cnotmatch '^[a-f0-9]{64}  (\.github/[a-zA-Z0-9_./-]+)$' -or
            $Matches[1].Split('/') -contains '..') { throw 'Invalid package inventory in test fixture.' }
        $Destination = Join-Path $Package $Matches[1]
        [void][IO.Directory]::CreateDirectory((Split-Path $Destination))
        Copy-Item -LiteralPath (Join-Path $Root $Matches[1]) -Destination $Destination
    }
    $Manifest = Join-Path $Package 'github-files.sha256'
    # Include bytes that a text conversion would alter in every successful preview.
    $BinaryPath = '.github/c2rust-ci/fixture.bin'
    [IO.File]::WriteAllBytes((Join-Path $Package $BinaryPath), [byte[]](255,0,13,10,128,26,10))
    $Inventory += "b683798ab9edff8a1ec86ab2eb2a5f1991d3b03761921b0a36bb2826fe926c66  $BinaryPath"
    $Inventory | Set-Content $Manifest
    $Extra = Join-Path $Package '.github/c2rust-ci/unlisted.txt'
    [IO.File]::WriteAllText($Extra,'unexpected file')
    Check-Preview 'unlisted package file' 'unlisted.txt' -Reject
    Remove-Item -LiteralPath $Extra
    Check-Preview 'absent vendor' 'vendor|Cargo.toml' -Reject
    git -C $Origin apply --index --whitespace=nowarn -- (Join-Path $Root 'C2Rust-Vendor-Prerequisite.patch')
    Save-Fixture 'vendor'
    $Base = git -C $Origin rev-parse HEAD
    Check-Preview 'valid installation previews review branch' 'review/.+'
    # Exercise the actual refspec and remote negotiation with Git's dry-run.
    $DrySource = $LocalSource.Replace("'push','--porcelain'", "'push','--dry-run','--porcelain'")
    if ($DrySource -ceq $LocalSource) { throw 'Fixture cannot identify the publisher push command.' }
    $DryRunPublisher = [ScriptBlock]::Create($DrySource)
    $RefsBefore = git -C $Origin show-ref
    $Receipt = (& $DryRunPublisher -PackageRoot $Package -Push 6>&1 | Out-String)
    if ($Receipt -notmatch "refs/heads/review/c2rust-ci-$Base" -or (git -C $Origin show-ref) -cne $RefsBefore) {
        throw "Expected a dry-run creating only the review ref: $Receipt"
    }
    Write-Host 'PASS review-only push dry-run'
    # Supply a different stored blob while leaving the source and manifest identical.
    $BlobSource = $LocalSource.Replace("'--no-filters','--',`$Source", "'--no-filters','--',`$Manifest")
    if ($BlobSource -ceq $LocalSource) { throw 'Fixture cannot substitute the stored blob input.' }
    $Publisher = [ScriptBlock]::Create($BlobSource)
    Check-Preview 'stored blob bytes' 'SHA-256' -Reject
    $Publisher = [ScriptBlock]::Create($LocalSource)
    Set-Content (Join-Path $Origin 'drift.txt') 'linux drift'
    Save-Fixture 'drift'
    Check-Preview 'kernel source drift' 'drift.txt' -Reject
    git -C $Origin reset --quiet --hard $Base
    Add-Content (Join-Path $Origin 'vendor/c2rust/Cargo.toml') '# change'
    Save-Fixture 'different compiler tree'
    Check-Preview 'unapproved vendor' 'vendor.*tree|tree.*vendor' -Reject
    git -C $Origin reset --quiet --hard $Base
    $Driver = '.github/c2rust-ci/Run-LinuxValidation.ps1'
    $Inventory | Where-Object { -not $_.EndsWith("  $Driver") } | Set-Content $Manifest
    Check-Preview 'missing manifest entry' 'Run-LinuxValidation.ps1' -Reject
    Remove-Item (Join-Path $Package $Driver)
    Check-Preview 'missing entry and package file' 'Run-LinuxValidation.ps1' -Reject
    Copy-Item -LiteralPath (Join-Path $Root $Driver) -Destination (Join-Path $Package $Driver)
    $Inventory | Set-Content $Manifest
    Copy-Item -LiteralPath (Join-Path $Package '.github') -Destination $Origin -Recurse
    Save-Fixture 'installed'
    $Installed = git -C $Origin rev-parse HEAD
    Check-Preview 'identical installation' 'No changes'
    git -C $Origin branch "review/c2rust-ci-$Base" $Installed
    git -C $Origin reset --quiet --hard $Base
    $Receipt = (& $DryRunPublisher -PackageRoot $Package -Push 6>&1 | Out-String)
    if ($Receipt -notmatch 'https://github.com/QuasarRay/linux/compare/') { throw 'Missing existing review URL.' }
    Write-Host 'PASS retry reuses exact review commit'
    git -C $Origin branch --force "review/c2rust-ci-$Base" $Base
    $Rejection = ''
    try { $null = & $DryRunPublisher -PackageRoot $Package -Push 6>&1 }
    catch { $Rejection = $_.Exception.Message }
    if ($Rejection -notmatch 'different change') { throw 'Conflicting review ref should fail before push.' }
    Write-Host 'PASS conflicting review ref'
    git -C $Origin reset --quiet --hard $Installed
    Remove-Item (Join-Path $Origin 'vendor/c2rust/Cargo.lock')
    Save-Fixture 'missing lockfile'
    Check-Preview 'missing lockfile before no-op' 'Cargo.lock' -Reject
    git -C $Origin reset --quiet --hard $Installed
    git -C $Origin mv $Driver '.github/c2rust-ci/run-linuxvalidation.ps1'
    Save-Fixture 'wrong case'
    Check-Preview 'file spelling' 'case|spelling' -Reject
    git -C $Origin reset --quiet --hard $Installed
    git -C $Origin mv '.github/c2rust-ci' '.github/C2Rust-CI'
    Save-Fixture 'directory spelling'
    Check-Preview 'directory spelling' 'case|spelling' -Reject
    git -C $Origin reset --quiet --hard $Installed
    git -C $Origin update-index --chmod=+x $Driver
    git -C $Origin commit --quiet -m 'mode'
    Check-Preview 'existing executable mode' 'mode|overwrite' -Reject
    if ($Failures.Count) { throw ($Failures -join [Environment]::NewLine) }
}
finally {
    Remove-Item -LiteralPath $Scratch -Recurse -Force
    Get-ChildItem Env: | Where-Object Name -Match $FixtureEnv | Remove-Item
    foreach ($Key in $Saved.Keys) { Set-Item "Env:$Key" $Saved[$Key] }
}
