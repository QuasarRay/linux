#requires -Version 7.4
param(
    [Parameter(Mandatory)] [ValidateSet('Compiler','Profile')] [string] $Task,
    [Parameter(Mandatory)] [string] $Evidence,
    [Parameter(Mandatory)] [string] $Bundle,
    [ValidatePattern('^[a-z0-9]+(?:-[a-z0-9]+)*$')] [string] $Suite,
    [switch] $InstallDependencies
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
. "$PSScriptRoot/CiTrace.ps1"

if ($Task -eq 'Profile' -and -not $Suite) { throw 'Profile requires -Suite' }
$Name = if ($Task -eq 'Profile') { $Suite } else { 'compiler' }
$Root = (Resolve-Path -LiteralPath "$PSScriptRoot/../..").Path
$Trace = New-CiTrace $Evidence ($Task.ToLowerInvariant()) $Name
$Evidence = $Trace.Directory
$Bundle = [IO.Path]::GetFullPath($Bundle)
$Work = "$Root/.c2rust-work/pipeline/$($Trace.Id)"
$CargoTarget = if ($env:CARGO_TARGET_DIR) { [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR) } else { "$Work/cargo" }
$Vendor = "$Root/vendor/c2rust"
$Pin = '5c986616994475d0e5f56f22dfddd2fadcd2c07b'
$TinyCborRepo = 'https://github.com/intel/tinycbor.git'
$TinyCborPin = 'd393c16f3eb30d0c47e6f9d92db62272f0ec4dc7'
$BundleFiles = @('c2rust-transpile','libc2rust_bitfields_derive.so','bindgen','linux-pin.pack')
$Failure = $null
$SavedEnvironment = @{}
$CurrentEnvironment = @{
    LC_ALL = 'C'
    PYTHONDONTWRITEBYTECODE = '1'
    CC = 'clang-19'
    CLANG_PATH = '/usr/bin/clang-19'
    LIBCLANG_PATH = '/usr/lib/llvm-19/lib'
    LLVM_CONFIG_PATH = '/usr/bin/llvm-config-19'
    CMAKE_CLANG_DIR = '/usr/lib/llvm-19/lib/cmake/clang'
    CMAKE_LLVM_DIR = '/usr/lib/llvm-19/lib/cmake/llvm'
    CARGO_BUILD_JOBS = '3'
    CARGO_PROFILE_DEV_DEBUG = '0'
    CARGO_PROFILE_DEV_INCREMENTAL = 'false'
    CARGO_TARGET_DIR = $CargoTarget
    PINNED_LINUX = $Pin
    KERNEL_SOURCE = $Root
    C2RUST_VENDOR = $Vendor
    RUSTC = $null
    RUSTUP_TOOLCHAIN = $null
    RUSTC_BOOTSTRAP = $null
    C2RUST_BIN = $null
    C2RUST_BITFIELDS_DERIVE = $null
    BINDGEN = $null
}

function Run {
    param([string] $Executable, [string[]] $ArgumentList, [string] $Log)
    Invoke-CiCommand $Trace $Executable $ArgumentList -Log $Log
}

function Select-StableRust([string] $Requested) {
    $Components = @('--no-self-update','--profile','minimal','--component','rust-src','--component','rustfmt')
    Run rustup (@('toolchain','install',$Requested) + $Components) "$Evidence/rustup-$Requested.log"
    $Version = Run rustc @("+$Requested",'--version')
    if ($Version -cnotmatch '^rustc (\d+\.\d+\.\d+) \(') {
        throw "Expected a released stable rustc, observed $Version"
    }
    $Resolved = $Matches[1]
    if ($Requested -eq 'stable') {
        Run rustup (@('toolchain','install',$Resolved) + $Components) "$Evidence/rustup-$Resolved.log"
    } elseif ($Requested -cne $Resolved) {
        throw "Expected rustc $Requested, observed $Version"
    }
    $env:RUSTUP_TOOLCHAIN = $Resolved
    $env:RUSTC = Run rustup @('which','--toolchain',$Resolved,'rustc')
    if ((Run $env:RUSTC @('--version')) -cne $Version) { throw 'Stable Rust changed while resolving the run toolchain' }
    $Trace.Context.rust_version = $Resolved
    return $Resolved
}

function Write-RunnerIdentity([string] $Version) {
    $Info = [ordered]@{
        checkout_sha = $Trace.Context.checkout_sha
        pinned_linux = $Pin
        vendor_tree = $VendorTree
        cargo_lock_sha256 = (Get-FileHash -LiteralPath "$Vendor/Cargo.lock").Hash
        selected_rust = $Version
        rustc = @(Run $env:RUSTC @('-vV'))
        cargo = @(Run cargo @('-vV'))
        rustfmt = @(Run rustfmt @('--version'))
        clang = @(Run $env:CLANG_PATH @('--version'))
        llvm = @(Run $env:LLVM_CONFIG_PATH @('--version'))
        qemu = @(Run qemu-system-x86_64 @('--version'))
        linker = @(Run ld @('--version'))
        host_cc = @(Run cc @('--version'))
        os_release = @(Get-Content -LiteralPath '/etc/os-release')
    }
    Write-CiJson "$Evidence/provisioned-tools.json" $Info
    Write-CiEvent $Trace 'runner_identity' $Info
    Run dpkg-query @('-W') "$Evidence/packages.log"
    Run df @('-B1',$Root) "$Evidence/disk-at-setup.log"
}

function Set-ScopedEnvironment([string] $Key, [AllowNull()] $Value) {
    if (-not $SavedEnvironment.ContainsKey($Key)) {
        $SavedEnvironment[$Key] = [Environment]::GetEnvironmentVariable($Key)
    }
    [Environment]::SetEnvironmentVariable($Key, $Value)
}

function Prepare-TinyCbor {
    $Mirror = "$Work/tinycbor.git"
    Run git @('init','--bare','--quiet','--initial-branch=pinned',$Mirror) "$Evidence/tinycbor-init.log"
    Run git @('-C',$Mirror,'fetch','--no-tags','--depth=1',$TinyCborRepo,
        "${TinyCborPin}:refs/heads/pinned") "$Evidence/tinycbor-fetch.log"
    if ((Run git @('-C',$Mirror,'rev-parse','HEAD')) -cne $TinyCborPin) { throw 'TinyCBOR mirror pin mismatch' }
    # CMake's existing ExternalProject build can now use the same verified source
    # for release and regression builds without a second network fetch.
    $Slot = [int]$env:GIT_CONFIG_COUNT
    $MirrorUri = [Uri]::new($Mirror).AbsoluteUri
    Set-ScopedEnvironment "GIT_CONFIG_KEY_$Slot" "url.$MirrorUri.insteadOf"
    Set-ScopedEnvironment "GIT_CONFIG_VALUE_$Slot" $TinyCborRepo
    Set-ScopedEnvironment 'GIT_CONFIG_COUNT' ($Slot + 1)
}

function Confirm-TinyCbor([string] $Release) {
    $Built = @(Get-ChildItem -LiteralPath "$Release/build" -Directory -Recurse -Filter 'tinycbor_build' |
        Where-Object { Test-Path -LiteralPath "$($_.FullName)/.git" })
    if ($Built.Count -ne 1) { throw "Expected one released TinyCBOR source checkout, found $($Built.Count)" }
    $Source = $Built[0].FullName
    $Head = Run git @('-C',$Source,'rev-parse','HEAD')
    if ($Head -cne $TinyCborPin) { throw "Unexpected TinyCBOR commit: $Head" }
    $Patch = "$Vendor/c2rust-ast-exporter/src/tinycbor_fix_build.patch"
    Run git @('-C',$Source,'apply','--reverse','--check',$Patch) "$Evidence/tinycbor-patch-check.log"
    Run git @('-C',$Source,'diff','--binary','HEAD') "$Evidence/tinycbor-source.diff"
    Write-CiJson "$Evidence/tinycbor-source.json" @{
        commit = $Head
        expected_patch_sha256 = (Get-FileHash -LiteralPath $Patch).Hash
        tracked_diff_sha256 = (Get-FileHash -LiteralPath "$Evidence/tinycbor-source.diff").Hash
    }
}

function Test-GeneratedProject([string] $Compiler, [string] $Version) {
    $Fixture = "$Vendor/tests/integration/freestanding-x86-varargs"
    $Project = "$Evidence/generated-project"
    [IO.Directory]::CreateDirectory($Project) | Out-Null
    Copy-Item -LiteralPath "$Fixture/varargs.c" -Destination "$Project/varargs.c"
    $CompileDb = @(@{ directory = $Project; file = "$Project/varargs.c"
                      arguments = @($env:CLANG_PATH,'-O2','-c',"$Project/varargs.c") })
    Write-CiJson "$Project/compile_commands.json" $CompileDb
    $Generated = "$Project/generated"
    Run $Compiler @('--fail-on-error','--emit-no-std','--modern-x86-va-list','--emit-build-files',
        '--c2rust-dir',$Vendor,'-o',$Generated,"$Project/compile_commands.json") "$Project/translate.log"
    $Metadata = "$Generated/rust-toolchain.toml"
    $Declared = $null
    if (Test-Path -LiteralPath $Metadata -PathType Leaf) {
        $Declaration = Select-String -CaseSensitive -LiteralPath $Metadata -Pattern '^\s*channel\s*=\s*"([^"]+)"'
        if ($Declaration) { $Declared = $Declaration.Matches[0].Groups[1].Value }
    }
    $Report = [ordered]@{
        selected = $Version
        declared_channel = $Declared
        declaration_differs = [bool]($Declared -and $Declared -cne $Version -and $Declared -cne 'stable')
        metadata_sha256 = if ($Declared) { (Get-FileHash -LiteralPath $Metadata).Hash } else { $null }
        stable_cargo_check = 'pending'
        cargo_build = 'pending'
        c_caller = 'pending'
    }
    $ReportPath = "$Evidence/generated-toolchain.json"
    Write-CiJson $ReportPath $Report
    Write-CiEvent $Trace 'generated_toolchain' $Report
    if ($Report.declaration_differs) {
        Write-Warning "Generated Cargo project declares $Declared. Testing the emitted project with stable Rust $Version."
    }
    $PreviousBootstrap = $env:RUSTC_BOOTSTRAP
    Push-Location -LiteralPath $Generated
    try {
        $env:RUSTC_BOOTSTRAP = $null
        $StrictExit = Invoke-CiCommand $Trace cargo @('check','--manifest-path',"$Generated/Cargo.toml",
            '--target-dir',"$Work/consumer-stable-only") -Log "$Project/cargo-stable-check.log" -AllowFailure
        $Report.stable_cargo_check = if ($StrictExit -eq 0) { 'passed' } else { 'failed' }
        Write-CiJson $ReportPath $Report
        $env:RUSTC_BOOTSTRAP = '1'
        $CargoExit = Invoke-CiCommand $Trace cargo @('build','--manifest-path',"$Generated/Cargo.toml",
            '--target-dir',"$Work/consumer-target") -Log "$Project/cargo-build.log" -AllowFailure
        $Report.cargo_build = if ($CargoExit -eq 0) { 'passed' } else { 'failed' }
        Write-CiJson $ReportPath $Report
        if ($CargoExit -ne 0) { throw "Stable Cargo could not build the emitted project (exit $CargoExit)" }
        $Library = "$Work/consumer-target/debug/libgenerated.a"
        $Report.cargo_archive_sha256 = (Get-FileHash -LiteralPath $Library).Hash
        Write-CiJson $ReportPath $Report
        Run $env:CLANG_PATH @('-no-pie',"$Fixture/check.c",$Library,'-ldl','-lpthread','-lm',
            '-o',"$Work/consumer-check") "$Project/link.log"
        $CallerExit = Invoke-CiCommand $Trace "$Work/consumer-check" @() -Log "$Project/check.log" -AllowFailure
        $Report.c_caller = if ($CallerExit -eq 0) { 'passed' } else { 'failed' }
        Write-CiJson $ReportPath $Report
        if ($CallerExit -ne 0) { throw "The generated project's original C caller exited $CallerExit" }
    } finally {
        Pop-Location
        $env:RUSTC_BOOTSTRAP = $PreviousBootstrap
    }
}

Push-Location -LiteralPath $Root
try {
    foreach ($Key in $CurrentEnvironment.Keys) {
        Set-ScopedEnvironment $Key $CurrentEnvironment[$Key]
    }
    Set-CiPhase $Trace 'source-preflight'
    $Trace.Context.checkout_sha = Run git @('rev-parse','HEAD')
    if ($env:GITHUB_SHA -and $Trace.Context.checkout_sha -cne $env:GITHUB_SHA) {
        throw 'Checkout does not match the SHA selected by GitHub'
    }
    foreach ($File in @('Cargo.toml','Cargo.lock')) {
        if (-not (Test-Path -LiteralPath "$Vendor/$File" -PathType Leaf)) {
            throw "Missing vendored C2Rust prerequisite: $File"
        }
    }
    $PinExit = Invoke-CiCommand $Trace git @('cat-file','-e',"$Pin^{commit}") -Log "$Evidence/pin-probe.log" -AllowFailure
    if ($Task -eq 'Profile') {
        $Candidate = Get-Content -Raw -LiteralPath "$Bundle/candidate.json" | ConvertFrom-Json -AsHashtable
        if ($Candidate.schema -ne 1 -or $Candidate.checkout_sha -cne $Trace.Context.checkout_sha -or
            $Candidate.pinned_linux -cne $Pin) {
            throw 'The downloaded compiler bundle does not describe this checkout and Linux pin'
        }
        if ((Get-FileHash -LiteralPath "$Bundle/linux-pin.pack").Hash -cne $Candidate.files['linux-pin.pack']) {
            throw 'Compiler bundle SHA-256 mismatch: linux-pin.pack'
        }
        if ($PinExit -ne 0) {
            Run python3 @("$PSScriptRoot/collect-evidence.py",'import-pin',$Root,$Pin,"$Bundle/linux-pin.pack") "$Evidence/pin-import.log"
        }
    } elseif ($PinExit -ne 0) {
        Run git @('fetch','--no-tags','--depth=1','origin',$Pin) "$Evidence/pin-fetch.log"
    }
    Run git @('diff','--exit-code',$Pin,'HEAD','--','.',':!.github/c2rust-ci',
        ':!.github/workflows/c2rust-linux.yml',':!vendor/c2rust') "$Evidence/pin-diff.log"
    Run git @('diff','--exit-code','HEAD','--','vendor/c2rust') "$Evidence/vendor-diff.log"
    $VendorTree = Run git @('rev-parse','HEAD:vendor/c2rust')
    if (@(Run git @('ls-files','--others','--','vendor/c2rust')).Count) {
        throw 'Vendored compiler has untracked inputs'
    }
    [IO.Directory]::CreateDirectory($Work) | Out-Null
    if ($InstallDependencies) {
        Set-CiPhase $Trace 'apt-dependencies'
        $Packages = @('build-essential','cmake','pkg-config','binutils','clang-19','llvm-19','llvm-19-dev',
            'libclang-19-dev','libclang-cpp19-dev','bc','bison','flex','libelf-dev','libssl-dev','python3',
            'qemu-system-x86','seabios','xz-utils','busybox-static','cpio','perl','gawk','diffutils','libc-bin','coreutils')
        Run sudo @('apt-get','update') "$Evidence/apt-update.log"
        Run sudo (@('apt-get','install','-y','--no-install-recommends') + $Packages) "$Evidence/apt-install.log"
    }
    Set-CiPhase $Trace 'stable-toolchain'
    if ($Task -eq 'Compiler') {
        $Version = Select-StableRust 'stable'
        Write-RunnerIdentity $Version
        Set-CiPhase $Trace 'harness-regressions'
        Run python3 @('-B','-m','unittest','discover','-s',"$PSScriptRoot/tests",'-p','test_*.py','-v') "$Evidence/harness-python.log"
        Run pwsh @('-NoLogo','-NoProfile','-File',"$PSScriptRoot/tests/Test-Trace.ps1") "$Evidence/harness-powershell.log"
        Run python3 @("$PSScriptRoot/collect-evidence.py",'inventory',$Root,"$PSScriptRoot/profiles.json",
            "$Evidence/coverage-inventory.json") "$Evidence/coverage-inventory.log"

        Set-CiPhase $Trace 'bindgen-and-release-compiler'
        Prepare-TinyCbor
        Run cargo @('install','bindgen-cli','--version','0.71.1','--locked','--root',"$Work/bindgen") "$Evidence/bindgen-build.log"
        Run cargo @('build','--manifest-path',"$Vendor/Cargo.toml",'--locked','--release','-p','c2rust','--bins',
            '--message-format=json-render-diagnostics') "$Evidence/cargo-release.jsonl"
        $Release = "$CargoTarget/release"
        Confirm-TinyCbor $Release
        $Compiler = "$Release/c2rust-transpile"
        Run python3 @("$PSScriptRoot/collect-evidence.py",'cargo-artifacts',"$Evidence/cargo-release.jsonl",
            "$Evidence/cargo-artifacts.json")
        $Artifacts = Get-Content -Raw -LiteralPath "$Evidence/cargo-artifacts.json" | ConvertFrom-Json

        Set-CiPhase $Trace 'compiler-regressions'
        $Smoke = @{ LinuxSource = $Root; Compiler = $Compiler; Clang = $env:CLANG_PATH
                    Evidence = "$Evidence/asm-objtool"; Trace = $Trace }
        & "$PSScriptRoot/Test-InlineAsmObjtool.ps1" @Smoke
        Run cargo @('test','--manifest-path',"$Vendor/Cargo.toml",'--locked','-p','c2rust-transpile',
            '--lib','--test','tokens','--test','snapshots','--','--skip','transpile_all') "$Evidence/transpiler-tests.log"
        Run cargo @('test','--manifest-path',"$Vendor/Cargo.toml",'--locked','-p','c2rust-asm-casts','--lib') "$Evidence/asm-casts-tests.log"
        Run cargo @('test','--manifest-path',"$Vendor/Cargo.toml",'--locked','-p','c2rust',
            '--features','modern-linux-varargs-tests') "$Evidence/cargo-tests.log"

        Set-CiPhase $Trace 'generated-cargo-project'
        Test-GeneratedProject $Compiler $Version
        Set-CiPhase $Trace 'compiler-bundle'
        [IO.Directory]::CreateDirectory($Bundle) | Out-Null
        if (@(Get-ChildItem -LiteralPath $Bundle -Force).Count) { throw "Compiler bundle directory is already in use: $Bundle" }
        Copy-Item -LiteralPath $Compiler -Destination "$Bundle/c2rust-transpile"
        Copy-Item -LiteralPath $Artifacts.bitfields_proc_macro -Destination "$Bundle/libc2rust_bitfields_derive.so"
        Copy-Item -LiteralPath "$Work/bindgen/bin/bindgen" -Destination "$Bundle/bindgen"
        Run python3 @("$PSScriptRoot/collect-evidence.py",'export-pin',$Root,$Pin,"$Bundle/linux-pin.pack") "$Evidence/pin-export.log"
        $Files = [ordered]@{}
        foreach ($File in $BundleFiles) {
            $Files[$File] = (Get-FileHash -LiteralPath "$Bundle/$File").Hash
        }
        $Candidate = [ordered]@{
            schema = 1; checkout_sha = $Trace.Context.checkout_sha; pinned_linux = $Pin
            vendor_tree = $VendorTree; rust_version = $Version; rustc = (Run $env:RUSTC @('--version'))
            cargo = (Run cargo @('--version')); files = $Files
        }
        $Trace.Context.compiler_sha256 = $Files['c2rust-transpile']
        Write-CiJson "$Bundle/candidate.json" $Candidate
        Write-CiJson "$Evidence/candidate.json" $Candidate
        if ($env:GITHUB_OUTPUT) {
            $Catalog = Get-Content -Raw -LiteralPath "$PSScriptRoot/profiles.json" | ConvertFrom-Json
            $Matrix = ConvertTo-Json -Compress -InputObject @{ suite = @($Catalog.id) }
            [IO.File]::AppendAllLines($env:GITHUB_OUTPUT, [string[]]@("matrix=$Matrix","rust_version=$Version"))
        }
    } else {
        if ($Candidate.vendor_tree -cne $VendorTree -or $Candidate.rust_version -cnotmatch '^\d+\.\d+\.\d+$') {
            throw 'The downloaded compiler bundle does not describe this source checkout and stable toolchain'
        }
        $Version = Select-StableRust $Candidate.rust_version
        if ((Run $env:RUSTC @('--version')) -cne $Candidate.rustc -or (Run cargo @('--version')) -cne $Candidate.cargo) {
            throw 'The profile Rust and Cargo toolchain differs from the compiler build'
        }
        Write-RunnerIdentity $Version

        Set-CiPhase $Trace 'compiler-bundle'
        foreach ($File in $BundleFiles) {
            if ((Get-FileHash -LiteralPath "$Bundle/$File").Hash -cne $Candidate.files[$File]) {
                throw "Compiler bundle SHA-256 mismatch: $File"
            }
        }
        Run chmod @('+x','--',"$Bundle/c2rust-transpile","$Bundle/bindgen")
        Copy-Item -LiteralPath "$Bundle/candidate.json" -Destination "$Evidence/candidate.json"
        $env:C2RUST_BIN = "$Bundle/c2rust-transpile"
        $env:C2RUST_BITFIELDS_DERIVE = "$Bundle/libc2rust_bitfields_derive.so"
        $env:BINDGEN = "$Bundle/bindgen"
        & "$PSScriptRoot/Run-LinuxValidation.ps1" -Suite $Suite -Trace $Trace
    }
    Run df @('-B1',$Root) "$Evidence/disk-at-finish.log"
} catch {
    $Failure = $_
    throw
} finally {
    Pop-Location
    foreach ($Key in $SavedEnvironment.Keys) {
        [Environment]::SetEnvironmentVariable($Key, $SavedEnvironment[$Key])
    }
    Complete-CiTrace $Trace $Failure
    Write-CiSummary $Trace
}
