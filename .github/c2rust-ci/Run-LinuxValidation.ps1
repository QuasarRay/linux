param(
    [Parameter(Mandatory)]
    [ValidatePattern('^[a-z0-9]+(?:-[a-z0-9]+)*$')]
    [string] $Suite,
    [hashtable] $Trace
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$PreviousLocale = $env:LC_ALL
$PreviousPythonBytecode = $env:PYTHONDONTWRITEBYTECODE
$env:LC_ALL = 'C'
$env:PYTHONDONTWRITEBYTECODE = '1'
$Profile = $Suite
$FortifiedString = $Profile -eq 'string-fortified'
$FortifiedUuid = $Profile -eq 'uuid-fortified'
$FortifiedHexdump = $Profile -eq 'hexdump-builtin-fortified'
$FortifiedBase64 = $Profile -eq 'base64-fortified'
$RequireFortify = $FortifiedString -or $FortifiedUuid -or $FortifiedHexdump -or $FortifiedBase64
if ($RequireFortify) { $Suite = $Profile -replace '-fortified$', '' }

function Value-OrDefault([string] $Name, [string] $Default) {
    $Value = [Environment]::GetEnvironmentVariable($Name)
    if ($Value) { return $Value }
    return $Default
}
function Invoke-Checked {
    param([string] $Executable, [string[]] $ArgumentList, [string] $Log)
    Invoke-CiCommand $Trace $Executable $ArgumentList -Log $Log
}
function File-Hash([string] $Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
}
function Assert-Same([string] $First, [string] $Second) {
    if ((File-Hash $First) -ne (File-Hash $Second)) { throw "Files differ: $First and $Second" }
}
function Assert-Match([string] $File, [string] $Pattern) {
    if (-not (Select-String -Quiet -CaseSensitive -LiteralPath $File -Pattern $Pattern)) {
        throw "$File missing expected pattern: $Pattern"
    }
}

. "$PSScriptRoot/CiTrace.ps1"
$Root = [IO.Path]::GetFullPath((Value-OrDefault 'KERNEL_SOURCE' "$PSScriptRoot/../.."))
$OwnTrace = $null -eq $Trace
if ($OwnTrace) {
    $Run = [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssZ') + '-' + [Guid]::NewGuid().ToString('n').Substring(0,8)
    $Trace = New-CiTrace (Value-OrDefault 'C2RUST_EVIDENCE' "$Root/.c2rust-work/$Profile/evidence/$Run") 'profile' $Profile
}
$Evidence = $Trace.Directory
$Failure = $null
$BuildLock = $null
$PreviousBootstrap = $env:RUSTC_BOOTSTRAP
try {
Set-CiPhase $Trace 'preflight'
$Vendor = (Resolve-Path -LiteralPath (Value-OrDefault 'C2RUST_VENDOR' "$Root/vendor/c2rust")).Path
$Pin = Value-OrDefault 'PINNED_LINUX' '5c986616994475d0e5f56f22dfddd2fadcd2c07b'
$Build = [IO.Path]::GetFullPath((Value-OrDefault 'KBUILD_OUTPUT' "$Root/.c2rust-work/$Profile/kbuild"))
$Support = "$Evidence/translator-support"
if ($Build -eq $Root -or $Build -eq $Evidence) { throw 'Use an isolated Kbuild output directory' }
$BuildLock = Open-CiBuildLock $Build
[IO.Directory]::CreateDirectory($Support) | Out-Null
$NativeCache = "$Build/.c2rust-native-cache-v1"
$PendingSwap = "$Build/.c2rust-object-swap-in-progress"
if (Test-Path -LiteralPath $PendingSwap) {
    throw 'Previous object replacement was interrupted. Use a fresh Kbuild output directory.'
}
if (-not (Test-Path -LiteralPath $NativeCache)) {
    if (Get-ChildItem -LiteralPath $Build -Force | Where-Object Name -CNE '.c2rust-build.lock' | Select-Object -First 1) {
        throw 'Unverified Kbuild cache. Use a fresh Kbuild output directory.'
    }
    New-Item -ItemType File -Path $NativeCache | Out-Null
}

function Invalidate-KernelLink {
    # Kbuild can otherwise keep vmlinux.o from before a copied object was
    # restored because Copy-Item preserves the original object's timestamp.
    foreach ($File in @('vmlinux.a','vmlinux.o','vmlinux.unstripped','vmlinux','arch/x86/boot/bzImage')) {
        $Output = Join-Path $Build $File
        if (Test-Path -LiteralPath $Output) { Remove-Item -LiteralPath $Output -Force }
    }
}

function Read-ConfigAssignments([string] $File, [bool] $DotConfig) {
    $Options = @{}
    foreach ($Line in (Get-Content -LiteralPath $File)) {
        if ($Line -match '^(CONFIG_[A-Z0-9_]+)=(.*)$') {
            $Key = $Matches[1]
            $Value = $Matches[2]
            # Kconfig quotes strings and escapes quotes/backslashes in .config,
            # but writes unescaped values in include/config/auto.conf.
            if ($DotConfig -and $Value.Length -ge 2 -and $Value.StartsWith('"') -and $Value.EndsWith('"')) {
                $Value = $Value.Substring(1, $Value.Length - 2) -replace '\\(["\\])', '$1'
            }
            $Options.Add($Key, $Value)
        }
    }
    return $Options
}

function Assert-CompiledConfig {
    $Requested = Read-ConfigAssignments "$Build/.config" $true
    $Compiled = Read-ConfigAssignments "$Build/include/config/auto.conf" $false
    if ($Requested.Count -eq 0 -or $Requested.Count -ne $Compiled.Count) {
        throw 'Kbuild compiled a different set of Kconfig options'
    }
    foreach ($Key in $Requested.Keys) {
        if (-not $Compiled.ContainsKey($Key) -or $Requested[$Key] -cne $Compiled[$Key]) {
            throw "Kbuild compiled a different value for $Key"
        }
    }
}

$Catalog = Get-Content -Raw -LiteralPath "$PSScriptRoot/profiles.json" | ConvertFrom-Json
$Row = @($Catalog | Where-Object id -CEQ $Profile)
if ($Row.Count -ne 1) { throw "Expected one configured Linux profile named $Profile" }
$ProfileSpec = $Row[0]
$Unit = $ProfileSpec.unit
$Test = $ProfileSpec.test
$AdditionalTest = $ProfileSpec.extra_test
$Symbols = @($ProfileSpec.symbols)
$Kconfig = $ProfileSpec.kconfig
$Filter = $ProfileSpec.filter
$Expected = $ProfileSpec.expected_cases
$Configuration = $ProfileSpec.config
$WarnOracle = $ProfileSpec.warning_oracle
Write-CiJson "$Evidence/profile.json" $ProfileSpec
Write-CiEvent $Trace 'profile_selected' $ProfileSpec

$sourceCheck = @('--exit-code', '--', '.', ':!.github/c2rust-ci',
                 ':!.github/workflows/c2rust-linux.yml', ':!vendor/c2rust')
Invoke-Checked git (@('-C', $Root, 'diff', $Pin, 'HEAD') + $sourceCheck) "$Evidence/source-diff.log"
Invoke-Checked git (@('-C', $Root, 'diff', 'HEAD') + $sourceCheck) "$Evidence/worktree-diff.log"
$LinuxPaths = @('--', '.', ':!.github/c2rust-ci', ':!.github/workflows/c2rust-linux.yml',
                 ':!vendor/c2rust', ':!.c2rust-work')
foreach ($OutputDirectory in @($Build,$Evidence)) {
    $OutputPath = [IO.Path]::GetRelativePath($Root, $OutputDirectory)
    if ($OutputPath -ne '.' -and $OutputPath -ne '..' -and -not $OutputPath.StartsWith('../')) {
        $LinuxPaths += ":(exclude,top,literal)$OutputPath"
    }
}
$Untracked = @(Invoke-Checked git (@('-C', $Root, 'ls-files', '--others') + $LinuxPaths))
$Untracked | Set-Content -LiteralPath "$Evidence/untracked-linux.log"
if ($Untracked.Count) { throw 'Extra files are present in the original Linux source tree. See untracked-linux.log.' }
if ((Invoke-Checked readlink @('-f','/bin/sh')) -match '/bash$') {
    throw 'Kbuild requires a POSIX sh that is not Bash (the Ubuntu runner uses dash)'
}

$CC = Value-OrDefault 'CC' 'clang-19'
$Rustc = Value-OrDefault 'RUSTC' 'rustc'
$Bindgen = Value-OrDefault 'BINDGEN' 'bindgen'
$LlvmAr = Value-OrDefault 'LLVM_AR_BIN' 'llvm-ar-19'
$Qemu = Value-OrDefault 'QEMU_BIN' 'qemu-system-x86_64'
$Jobs = Value-OrDefault 'JOBS' '4'
$Compiler = (Resolve-Path (Value-OrDefault 'C2RUST_BIN' "$Root/.c2rust-work/cargo/debug/c2rust-transpile")).Path
Copy-Item -LiteralPath $env:C2RUST_BITFIELDS_DERIVE -Destination "$Support/libc2rust_bitfields_derive.so" -Force
$Base = $Unit.Split('/')[-1]
$Trace.Context.checkout_sha = Invoke-Checked git @('-C',$Root,'rev-parse','HEAD')
$Trace.Context.pinned_linux = $Pin
$Trace.Context.compiler_sha256 = File-Hash $Compiler
$Trace.Context.rustc = (Invoke-Checked $Rustc @('--version'))
$BuildIdentity = [ordered]@{
    checkout_sha = $Trace.Context.checkout_sha
    pinned_linux = $Pin
    vendor_directory = $Vendor
    compiler_sha256 = $Trace.Context.compiler_sha256
    bitfield_proc_macro_sha256 = File-Hash "$Support/libc2rust_bitfields_derive.so"
    rustup_toolchain = $env:RUSTUP_TOOLCHAIN
    rustc = @(Invoke-Checked $Rustc @('-vV'))
    cargo = @(Invoke-Checked cargo @('-vV'))
    clang = @(Invoke-Checked $CC @('--version'))
    bindgen = @(Invoke-Checked $Bindgen @('--version'))
    libclang_path = $env:LIBCLANG_PATH
    linker = @(Invoke-Checked ld @('--version'))[0]
    qemu = @(Invoke-Checked $Qemu @('--version'))[0]
    source_sha256 = File-Hash "$Root/$Unit.c"
    original_test_source_sha256 = File-Hash "$Root/$Test.c"
}
Invoke-Checked $Bindgen @("$Root/scripts/rust_is_available_bindgen_libclang.h") "$Evidence/bindgen-libclang.log"
$LoadedClang = Select-String -CaseSensitive -LiteralPath "$Evidence/bindgen-libclang.log" -Pattern 'clang version (\d+\.\d+\.\d+)'
if (-not $LoadedClang -or $BuildIdentity.clang[0] -cnotmatch 'clang version (\d+\.\d+\.\d+)') {
    throw 'Unable to identify both Clang versions from the selected driver and bindgen probe'
}
$BuildIdentity.bindgen_libclang_version = @($LoadedClang)[0].Matches[0].Groups[1].Value
if ($BuildIdentity.bindgen_libclang_version -cne $Matches[1]) {
    throw 'Bindgen loaded a different libclang version than Kbuild uses. See bindgen-libclang.log.'
}
Write-CiJson "$Evidence/build-identity.json" $BuildIdentity
Write-CiEvent $Trace 'build_identity' $BuildIdentity
$KbuildTimestamp = Invoke-Checked git @('-C', $Root, 'show', '-s', '--format=%cI', $Pin)
$Make = @('-C', $Root, "-j$Jobs", "O=$Build", 'ARCH=x86_64', 'SHELL=/bin/sh', "CC=$CC", 'LD=ld',
          "RUSTC=$Rustc", "BINDGEN=$Bindgen", 'KBUILD_BUILD_VERSION=1',
          "KBUILD_BUILD_TIMESTAMP=$KbuildTimestamp", 'KBUILD_BUILD_USER=c2rust-ci', 'KBUILD_BUILD_HOST=linux-validation')
foreach ($Name in @('HOSTCFLAGS','HOSTLDFLAGS')) {
    $Value = [Environment]::GetEnvironmentVariable("KBUILD_$Name")
    if ($Value) { $Make += "$Name=$Value" }
}
$Make += 'bzImage'
Set-CiPhase $Trace 'configure'
if ($RequireFortify) {
    $Config = Get-Content -Raw -LiteralPath "$PSScriptRoot/configs/$Configuration.config"
    if ($Config -notmatch '(?m)^# CONFIG_FORTIFY_SOURCE is not set$') {
        throw 'Expected an explicit disabled FORTIFY_SOURCE setting in the base config'
    }
    $Config = $Config -replace '(?m)^# CONFIG_FORTIFY_SOURCE is not set$', 'CONFIG_FORTIFY_SOURCE=y'
    if ($FortifiedHexdump) {
        if ($Config -notmatch '(?m)^# CONFIG_TEST_HEXDUMP is not set$') {
            throw 'Expected an explicit disabled TEST_HEXDUMP setting in the base config'
        }
        $Config = $Config -replace '(?m)^# CONFIG_TEST_HEXDUMP is not set$', 'CONFIG_TEST_HEXDUMP=y'
    }
    $Config | Set-Content -NoNewline -LiteralPath "$Build/.config"
} elseif ($Suite -eq 'cpumask-wide') {
    $Config = Get-Content -Raw -LiteralPath "$PSScriptRoot/configs/$Configuration.config"
    if ($Config -notmatch '(?m)^CONFIG_NR_CPUS=4$') { throw 'Expected a four-CPU base configuration' }
    $Config -replace '(?m)^CONFIG_NR_CPUS=4$', 'CONFIG_NR_CPUS=128' |
        Set-Content -NoNewline -LiteralPath "$Build/.config"
} elseif ($Suite -eq 'curve25519') {
    $Config = Get-Content -Raw -LiteralPath "$PSScriptRoot/configs/$Configuration.config"
    $Config = $Config -replace '(?m)^CONFIG_KUNIT_ALL_TESTS=y$', '# CONFIG_KUNIT_ALL_TESTS is not set'
    foreach ($Option in @('CRYPTO_LIB_ENABLE_ALL_FOR_KUNIT',$Kconfig,'CRYPTO_LIB_BENCHMARK')) {
        $Pattern = "(?m)^(# CONFIG_${Option} is not set|CONFIG_${Option}=.*)$"
        if ($Config -match $Pattern) {
            $Config = $Config -replace $Pattern, "CONFIG_${Option}=y"
        } else {
            $Config += "`nCONFIG_${Option}=y`n"
        }
    }
    $Config | Set-Content -NoNewline -LiteralPath "$Build/.config"
} elseif ($Suite -in @('objagg-builtin','parman-builtin')) {
    # The original Kconfig exposes these generic libraries with COMPILE_TEST.
    $Config = Get-Content -Raw -LiteralPath "$PSScriptRoot/configs/$Configuration.config"
    foreach ($Option in @('COMPILE_TEST','OBJAGG','TEST_OBJAGG','PARMAN','TEST_PARMAN')) {
        $Pattern = "(?m)^(# CONFIG_${Option} is not set|CONFIG_${Option}=.*)$"
        if ($Config -match $Pattern) {
            $Config = $Config -replace $Pattern, "CONFIG_${Option}=y"
        } else {
            $Config += "`nCONFIG_${Option}=y`n"
        }
    }
    $Config | Set-Content -NoNewline -LiteralPath "$Build/.config"
} elseif ($Suite -in @('hexdump-builtin','bitmap-builtin','bitmap-str-builtin','kstrtox-builtin','xarray-builtin','rbtree-builtin','xarray-multi-builtin','interval-tree-builtin','memcat-p-builtin','workqueue-ww-mutex')) {
    # The original module-init test is built in; KUnit exec only reboots the guest.
    $Config = Get-Content -Raw -LiteralPath "$PSScriptRoot/configs/$Configuration.config"
    if ($Config -notmatch "(?m)^# CONFIG_${Kconfig} is not set$") {
        throw "Expected an explicit disabled $Kconfig setting in the base config"
    }
    if ($Suite -eq 'xarray-multi-builtin') {
        if ($Config -notmatch '(?m)^# CONFIG_HUGETLBFS is not set$') {
            throw 'Expected an explicit disabled HUGETLBFS setting in the base config'
        }
        $Config = $Config -replace '(?m)^# CONFIG_HUGETLBFS is not set$', 'CONFIG_HUGETLBFS=y'
    }
    if ($WarnOracle) {
        # The original assertions use WARN; in a CONFIG_BUG=n kernel they cannot report.
        if ($Config -notmatch '(?m)^# CONFIG_BUG is not set$') {
            throw 'Expected an explicit disabled CONFIG_BUG setting in the base config'
        }
        $Config = $Config -replace '(?m)^# CONFIG_BUG is not set$', 'CONFIG_BUG=y'
    }
    $Config -replace "(?m)^# CONFIG_${Kconfig} is not set$", "CONFIG_${Kconfig}=y" |
        Set-Content -NoNewline -LiteralPath "$Build/.config"
} else {
    Copy-Item -LiteralPath "$PSScriptRoot/configs/$Configuration.config" -Destination "$Build/.config" -Force
}
# Copy-Item can preserve an older profile timestamp. Force Kconfig to
# regenerate the values used by the build when switching cached profiles.
[IO.File]::SetLastWriteTimeUtc("$Build/.config", [DateTime]::UtcNow)
Copy-Item -LiteralPath "$Build/.config" -Destination "$Evidence/requested.config"
if ($WarnOracle -or $Suite -in @('xarray-multi-builtin','objagg-builtin','parman-builtin','cpumask-wide','workqueue-ww-mutex','curve25519')) {
    # Apply defaults for options revealed by the copied Kconfig options without a prompt.
    $Olddefconfig = $Make[0..($Make.Count - 2)] + @('olddefconfig')
    Invoke-Checked make $Olddefconfig "$Evidence/olddefconfig.log"
}
Set-CiPhase $Trace 'native-kbuild'
Invalidate-KernelLink
Invoke-Checked make $Make "$Evidence/kbuild-native.log"
Assert-Match "$Evidence/kbuild-native.log" 'LD\s+vmlinux[.]o$'
Assert-CompiledConfig
Copy-Item "$Build/.config" "$Evidence/effective.config"
Copy-Item "$Build/include/config/auto.conf" "$Evidence/kbuild-compiled.config"
Copy-Item -LiteralPath "$Build/scripts/target.json" -Destination "$Evidence/kernel-rust-target.json"
Invoke-Checked python3 @("$PSScriptRoot/collect-evidence.py", 'configuration-delta', "$Evidence/requested.config",
    "$Evidence/effective.config", "$Evidence/kconfig-delta.json")
foreach ($Option in @('RUST','KUNIT',$Kconfig)) { Assert-Match "$Build/.config" "^CONFIG_${Option}=y$" }
if ($RequireFortify) {
    Assert-Match "$Evidence/kbuild-compiled.config" '^CONFIG_FORTIFY_SOURCE=y$'
}
if ($FortifiedString) {
    Assert-Match "$Evidence/kbuild-compiled.config" '^CONFIG_STRING_KUNIT_BENCH=y$'
}
if ($FortifiedHexdump) {
    Assert-Match "$Evidence/kbuild-compiled.config" '^CONFIG_TEST_HEXDUMP=y$'
}
if ($FortifiedBase64) {
    Assert-Match "$Evidence/kbuild-compiled.config" '^CONFIG_BASE64_KUNIT=y$'
}
if ($Suite -eq 'curve25519') {
    foreach ($Option in @('CRYPTO_LIB_CURVE25519_ARCH','CRYPTO_LIB_BENCHMARK')) {
        Assert-Match "$Build/.config" "^CONFIG_${Option}=y$"
    }
}
if ($Suite -eq 'xarray-multi-builtin') {
    Assert-Match "$Build/.config" '^CONFIG_HUGETLBFS=y$'
    Assert-Match "$Build/.config" '^CONFIG_XARRAY_MULTI=y$'
}
if ($Suite -in @('objagg-builtin','parman-builtin')) {
    foreach ($Required in @('COMPILE_TEST','OBJAGG','TEST_OBJAGG','PARMAN','TEST_PARMAN')) {
        Assert-Match "$Build/.config" "^CONFIG_${Required}=y$"
    }
}
if ($WarnOracle) {
    Assert-Match "$Build/.config" '^CONFIG_BUG=y$'
    Assert-Match "$Build/.config" '^CONFIG_GENERIC_BUG=y$'
}
if ($Suite -eq 'cpumask-wide') {
    Assert-Match "$Build/.config" '^CONFIG_NR_CPUS=128$'
}
Copy-Item "$Build/$Unit.o" "$Evidence/$Base.native.o"
Copy-Item "$Build/$Test.o" "$Evidence/test.native.o"
Copy-Item -LiteralPath "$Build/.vmlinux.o.cmd" -Destination "$Evidence/native-link-command.txt"
Invoke-Checked python3 @("$PSScriptRoot/collect-evidence.py", 'archive-input', "$Build/.vmlinux.o.cmd",
    "$Unit.o", "$Evidence/$Base.native.o", "$Evidence/native-link-input.json")
if ($WarnOracle) {
    Invoke-Checked readelf @('-SW',"$Evidence/test.native.o") |
        Set-Content -LiteralPath "$Evidence/original-test-sections.log"
    Assert-Match "$Evidence/original-test-sections.log" '\s__bug_table\s+PROGBITS\s+\S+\s+\S+\s+[0-9a-f]*[1-9a-f][0-9a-f]*\s'
}
if ($ProfileSpec.named_imports -and -not $FortifiedString) {
    $OriginalImports = Invoke-Checked nm @('-u',"$Evidence/test.native.o")
    $OriginalImports | Set-Content "$Evidence/original-test-imports.log"
    foreach ($Symbol in $Symbols) {
        Assert-Match "$Evidence/original-test-imports.log" "\bU $([regex]::Escape($Symbol))$"
    }
}
if ($FortifiedString) {
    $StringImports = Invoke-Checked nm @('-u',"$Evidence/test.native.o")
    $StringImports | Set-Content "$Evidence/original-test-imports.log"
    foreach ($Symbol in @('__fortify_panic','sized_strscpy','strcasecmp','strncasecmp',
                          'strnchr','strnlen','strrchr','strspn')) {
        Assert-Match "$Evidence/original-test-imports.log" "\bU $([regex]::Escape($Symbol))$"
    }
}
if ($AdditionalTest) {
    Assert-Match "$Build/.config" '^CONFIG_SCANF_KUNIT_TEST=y$'
    Copy-Item "$Build/$AdditionalTest.o" "$Evidence/test-scanf.native.o"
}
Copy-Item "$Build/arch/x86/boot/bzImage" "$Evidence/native.bzImage"
Copy-Item "$Build/vmlinux" "$Evidence/native.vmlinux"
@(
    "Pinned Linux: $Pin", (Invoke-Checked git @('-C',$Root,'rev-parse','HEAD')),
    (Invoke-Checked $CC @('--version')), (Invoke-Checked $Rustc @('--version')),
    (Invoke-Checked $Qemu @('--version')), "C2Rust SHA256: $(File-Hash $Compiler)"
) | Set-Content "$Evidence/build-source.txt"

$UnitDirectory = [IO.Path]::GetDirectoryName($Unit)
Set-CiPhase $Trace 'c-to-rust'
Invoke-Checked python3 @("$Root/scripts/clang-tools/gen_compile_commands.py", '-d', $Build,
    '-o', "$Evidence/compile_commands.json", "$Build/$UnitDirectory")
Invoke-Checked python3 @("$PSScriptRoot/collect-evidence.py", 'compile-command', "$Evidence/compile_commands.json",
    "$Root/$Unit.c", "$Evidence/selected-compile-command.json")
$Translation = @('--fail-on-error','--emit-no-std','--overwrite-existing',
    '-o',"$Evidence/generated","$Evidence/selected-compile-command.json")
if ($ProfileSpec.modern_varargs) {
    $Translation = @('--modern-x86-va-list') + $Translation
}
$GeneratedDir = "$Evidence/generated"
if (Test-Path -LiteralPath $GeneratedDir) { Remove-Item -LiteralPath $GeneratedDir -Recurse -Force }
Invoke-Checked $Compiler $Translation "$Evidence/translate.log"

function Get-GeneratedManifest {
    $Files = @(Get-ChildItem -LiteralPath $GeneratedDir -Recurse -File -Force |
        Sort-Object -Property FullName -CaseSensitive)
    if ($Files.Count -eq 0) { throw 'C2Rust emitted no files' }
    foreach ($File in $Files) {
        if ($File.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Unexpected linked output: $($File.FullName)"
        }
        "$(File-Hash $File.FullName)  $([IO.Path]::GetRelativePath($GeneratedDir, $File.FullName))"
    }
}
function Assert-GeneratedUnchanged([string] $Phase) {
    $After = @(Get-GeneratedManifest)
    $After | Set-Content -LiteralPath "$Evidence/generated-$Phase.sha256"
    if (($GeneratedBefore -join "`n") -cne ($After -join "`n")) {
        throw "C2Rust output bytes or file set changed: $Phase"
    }
}
$GeneratedBefore = @(Get-GeneratedManifest)
$GeneratedBefore | Set-Content -LiteralPath "$Evidence/generated-before.sha256"
$GeneratedBase = $Base.Replace('-', '_')
$Generated = "$Evidence/generated/src/$GeneratedBase.rs"
$GeneratedHash = File-Hash $Generated
"$GeneratedHash  $Generated" | Set-Content "$Evidence/generated.sha256"

Set-CiPhase $Trace 'rust-object'
$env:RUSTC_BOOTSTRAP = '1'
Write-CiEvent $Trace 'rust_codegen_environment' @{
    rustup_toolchain = $env:RUSTUP_TOOLCHAIN; rustc_bootstrap = $env:RUSTC_BOOTSTRAP
    target = 'kernel-rust-target.json'; kbuild_configuration = 'kbuild-compiled.config'
}
$Common = @('--edition=2021','-Zunstable-options','--sysroot=/dev/null','--target',"$Build/scripts/target.json",
    '-L',"dependency=$Build/rust",'--extern',"core=$Build/rust/libcore.rmeta",
    '--extern',"compiler_builtins=$Build/rust/libcompiler_builtins.rmeta",
    '-Cpanic=abort','-Cembed-bitcode=no','-Copt-level=s','-Coverflow-checks=no','-Cforce-unwind-tables=no',
    '-Crelocation-model=static','-Cno-redzone=yes','-Ccode-model=kernel','-Csymbol-mangling-version=v0',
    '-Ctarget-feature=-sse,-sse2,-sse3,-ssse3,-sse4.1,-sse4.2,-avx,-avx2','-Zfunction-sections=y')
Invoke-Checked $Rustc ($Common + @('--crate-name','c2rust_bitfields','--crate-type=rlib','--cfg','feature="no_std"',
    '--extern',"c2rust_bitfields_derive=$Support/libc2rust_bitfields_derive.so",
    "$Vendor/c2rust-bitfields/src/lib.rs",'-o',"$Support/libc2rust_bitfields.rlib")) "$Evidence/support-bitfields.log"
Invoke-Checked $Rustc ($Common + @('--crate-name','c2rust_asm_casts','--crate-type=rlib',
    "$Vendor/c2rust-asm-casts/src/lib.rs",'-o',"$Support/libc2rust_asm_casts.rlib")) "$Evidence/support-asm.log"
$RustArguments = $Common + @('-L',"dependency=$Support",
    '--extern',"c2rust_bitfields=$Support/libc2rust_bitfields.rlib",
    '--extern',"c2rust_asm_casts=$Support/libc2rust_asm_casts.rlib",
    '--error-format=json','--crate-type','lib','--emit=obj',$Generated,'-o',"$Evidence/$Base.rust.o")
$RustExit = Invoke-CiCommand $Trace $Rustc $RustArguments -Log "$Evidence/rustc.jsonl" -AllowFailure
Invoke-Checked python3 @("$PSScriptRoot/collect-evidence.py", 'rustc', "$Evidence/rustc.jsonl",
    "$Evidence/rustc-diagnostics.json", "$Evidence/rustc.log")
$Diagnostics = Get-Content -Raw -LiteralPath "$Evidence/rustc-diagnostics.json" | ConvertFrom-Json
Write-CiEvent $Trace 'rustc_diagnostics' @{
    warnings = $Diagnostics.warning_count
    errors = $Diagnostics.error_count
    review = $Diagnostics.review_count
    report = 'rustc-diagnostics.json'
}
if ($RustExit -ne 0) { throw "Replacement rustc exited $RustExit. See rustc.log and rustc-diagnostics.json." }
if ((File-Hash $Generated) -ne $GeneratedHash) { throw 'Generated Rust was modified' }
Assert-GeneratedUnchanged 'after-rustc'
Write-Host 'Generated output manifest unchanged after Rust compilation.' 
if ($Suite -in @('workqueue','workqueue-ww-mutex')) {
    $Undefined = Invoke-Checked nm @('-u',"$Evidence/$Base.rust.o")
    $Undefined | Set-Content "$Evidence/workqueue-original-assertions.log"
    if ($Undefined -match '__compiletime_assert_') {
        throw 'Generated workqueue retained a compile-time assertion call'
    }
}

Set-CiPhase $Trace 'object-and-objtool'
$Stage = "$Evidence/$Base.stage.o"
Copy-Item "$Evidence/$Base.rust.o" $Stage
foreach ($Variant in @('native', 'rust')) {
    $Stem = "$Evidence/$Base.$Variant"
    Invoke-Checked readelf @('-eW', "$Stem.o") "$Stem.elf.log"
    Invoke-Checked readelf @('-rW', "$Stem.o") "$Stem.relocations.log"
    Invoke-Checked readelf @('-sW', "$Stem.o") "$Stem.symbols.log"
}
$Sections = Invoke-Checked readelf @('-SW',$Stage)
$SymbolsRaw = Invoke-Checked nm @('-a',$Stage)
$Sections + $SymbolsRaw | Set-Content "$Evidence/object-layout.log"
if (($Sections + $SymbolsRaw) -match '\.init_array|run_static_initializers') {
    throw 'Freestanding object requires a hosted static constructor'
}

function Run-ObjTool([string] $Object) {
    Push-Location $Build
    try {
        $ObjtoolLog = "$Evidence/objtool-$([IO.Path]::GetFileName($Object)).log"
        Invoke-Checked "$Build/tools/objtool/objtool" @('--hacks=jump_label','--hacks=noinstr','--static-call','--uaccess','--werror',$Object) $ObjtoolLog
        "Objtool passed with --werror: $([IO.Path]::GetFileName($Object))" | Add-Content -LiteralPath $ObjtoolLog
    } finally { Pop-Location }
}
Run-ObjTool $Stage
if ((Invoke-Checked nm @('-u',"$Evidence/$Base.rust.o")) -match 'c2rust_bitfields') {
    New-Item -ItemType Directory -Force "$Support/objects" | Out-Null
    Push-Location "$Support/objects"
    try { Invoke-Checked $LlvmAr @('x',"$Support/libc2rust_bitfields.rlib") } finally { Pop-Location }
    $Objects = @(Get-ChildItem "$Support/objects" -Filter '*.o' -File | ForEach-Object FullName)
    if ($Objects.Count -eq 0) { throw 'No compiled bitfield support was extracted' }
    foreach ($Object in $Objects) { Run-ObjTool $Object }
    Invoke-Checked ld (@('-r','-o',"$Evidence/$Base.complete.o",$Stage) + $Objects)
    Move-Item "$Evidence/$Base.complete.o" $Stage -Force
}
Invoke-Checked python3 @("$PSScriptRoot/verify-exports.py", '--objects', "$Evidence/$Base.native.o", $Stage) "$Evidence/exports.log"
Set-CiPhase $Trace 'mixed-kbuild'
New-Item -ItemType File -Path $PendingSwap | Out-Null
try {
    Copy-Item -LiteralPath $Stage -Destination "$Build/$Unit.o" -Force
    [IO.File]::SetLastWriteTimeUtc("$Build/$Unit.o", [DateTime]::UtcNow)
    Invalidate-KernelLink
    Invoke-Checked make $Make "$Evidence/kbuild-mixed.log"
    Assert-Match "$Evidence/kbuild-mixed.log" 'LD\s+vmlinux[.]o$'
    Assert-Same $Stage "$Build/$Unit.o"
    Assert-Same "$Evidence/test.native.o" "$Build/$Test.o"
    if ($AdditionalTest) { Assert-Same "$Evidence/test-scanf.native.o" "$Build/$AdditionalTest.o" }
    Assert-Same "$Evidence/effective.config" "$Build/.config"
    Assert-Same "$Evidence/kbuild-compiled.config" "$Build/include/config/auto.conf"
    Copy-Item -LiteralPath "$Build/.vmlinux.o.cmd" -Destination "$Evidence/mixed-link-command.txt"
    Invoke-Checked python3 @("$PSScriptRoot/collect-evidence.py", 'archive-input', "$Build/.vmlinux.o.cmd",
        "$Unit.o", $Stage, "$Evidence/mixed-link-input.json")
    Copy-Item "$Build/arch/x86/boot/bzImage" "$Evidence/mixed.bzImage"
    Copy-Item "$Build/vmlinux" "$Evidence/mixed.vmlinux"
} finally {
    Copy-Item -LiteralPath "$Evidence/$Base.native.o" -Destination "$Build/$Unit.o" -Force
    Assert-Same "$Evidence/$Base.native.o" "$Build/$Unit.o"
    [IO.File]::SetLastWriteTimeUtc("$Build/$Unit.o", [DateTime]::UtcNow)
    Invalidate-KernelLink
    Remove-Item -LiteralPath $PendingSwap -Force
    Write-CiEvent $Trace 'native_object_restored' @{ unit = "$Unit.o"; sha256 = File-Hash "$Build/$Unit.o" }
}
Set-CiPhase $Trace 'linked-evidence'
$ImageFiles = @('native.bzImage','mixed.bzImage','native.vmlinux','mixed.vmlinux','test.native.o',"$Base.stage.o")
$ImageFiles | ForEach-Object { "$(File-Hash "$Evidence/$_")  $_" } |
    Set-Content -LiteralPath "$Evidence/image-and-test.sha256"
Write-CiEvent $Trace 'image_comparison' @{
    matching_boot_image = (File-Hash "$Evidence/native.bzImage") -eq (File-Hash "$Evidence/mixed.bzImage")
    manifest = 'image-and-test.sha256'
}
foreach ($Symbol in $Symbols) {
    foreach ($Variant in @('native','mixed')) {
        Invoke-Checked objdump @("--disassemble=$Symbol","$Evidence/$Variant.vmlinux") "$Evidence/$Symbol.$Variant-vmlinux.dis"
    }
    Invoke-Checked objdump @("--disassemble=$Symbol",$Stage) "$Evidence/$Symbol.rust.dis"
    Invoke-Checked objdump @("--disassemble=$Symbol","$Evidence/$Base.native.o") "$Evidence/$Symbol.native.dis"
}
$LinkInputs = @('--json',"$Evidence/link-verification.json","$Evidence/$Base.native.o",$Stage,
    "$Evidence/native.vmlinux","$Evidence/mixed.vmlinux")
if ($Suite -eq 'kernel-init-task') {
    Invoke-Checked python3 (@("$PSScriptRoot/verify-linked-init-task.py") + $LinkInputs) "$Evidence/linked.log"
} else {
    Invoke-Checked python3 (@("$PSScriptRoot/verify-linked-elf-function.py") + $LinkInputs + $Symbols) "$Evidence/linked.log"
}
$IsaHelpers = @{}
if ($Suite -eq 'curve25519') {
    foreach ($Variant in @('native','mixed')) {
        $Object = if ($Variant -eq 'native') { "$Evidence/$Base.native.o" } else { $Stage }
        $Report = "$Evidence/$Variant-isa-source-symbols.json"
        Invoke-Checked python3 @("$PSScriptRoot/collect-evidence.py", 'isa-symbols', $Object, $Report)
        $IsaHelpers[$Variant] = @(Get-Content -Raw -LiteralPath $Report | ConvertFrom-Json)
    }
}

function Boot-KUnit([string] $Variant, [string] $Suffix, [string] $Pattern, [int] $RequiredCases = $Expected) {
    $QemuOptions = @()
    if ($env:QEMU_BIOS_DIR) { $QemuOptions += @('-L',$env:QEMU_BIOS_DIR) }
    $Bios = $env:QEMU_BIOS_ROM
    if ($Suite -eq 'cpumask-wide') {
        $Bios = Value-OrDefault 'C2RUST_CPUMASK_BIOS_ROM' '/usr/share/seabios/bios-256k.bin'
        if (-not (Test-Path -LiteralPath $Bios -PathType Leaf)) { throw 'SeaBIOS required for the wide cpumask profile' }
    }
    if ($Bios) { $QemuOptions += @('-bios',$Bios) }
    $Cmdline = 'console=ttyS0 earlycon=uart8250,io,0x3f8 panic=1 nokaslr kunit.enable=1 kunit_shutdown=reboot'
    if ($Pattern) {
        # The focused suites do not need PS/2 input. Its async probe can
        # interleave console messages with the original parser's KTAP header.
        $Cmdline += " i8042.nokbd i8042.noaux kunit.filter_glob=$Pattern"
    }
    if ($Suite -in @('kstrtox-builtin','rbtree-builtin','interval-tree-builtin','memcat-p-builtin','objagg-builtin','parman-builtin','workqueue-ww-mutex')) {
        # Observe each original built-in initcall and halt on assertion warnings.
        $Cmdline += ' initcall_debug loglevel=8 panic_on_warn=1'
    }
    $Smp = '2'
    $Machine = @('-machine','accel=tcg')
    if ($Suite -eq 'cpumask-wide') {
        # Cross the 64-bit mask boundary while starting only two guest CPUs.
        $Smp = '65,maxcpus=65'
        $Machine = @('-machine','pc','-accel','tcg,thread=single')
        $Cmdline += ' maxcpus=2'
    }
    $Cpu = 'max'
    if ($Suite -eq 'crc32-scalar') {
        # The original dispatch tests require SSE4.2 (CRC32) and PCLMULQDQ.
        # Mask those features in the emulated CPU without editing the test or arch code.
        $Cpu = 'max,-sse4.2,-pclmulqdq,-vpclmulqdq'
    }
    if ($Suite -eq 'curve25519') { $Cpu = 'max,+bmi2,+adx' }
    $Tag = "$Variant$Suffix"
    $QemuOptions += @(Get-CiQemuTraceOptions $Trace $Variant $Tag $Symbols $IsaHelpers[$Variant])
    $Log = "$Evidence/$Tag.ktap"
    $Parse = "$Evidence/$Tag-parser.log"
    $QemuArguments = @((Value-OrDefault 'QEMU_TIMEOUT' '420'),$Qemu) + $QemuOptions + $Machine +
        @('-cpu',$Cpu,'-nographic','-vga','none','-monitor','none','-nic','none','-m','2048','-smp',$Smp,
          '-kernel',"$Evidence/$Variant.bzImage",'-no-reboot','-append',$Cmdline)
    $BootExit = Invoke-CiCommand $Trace timeout (@('--kill-after=5s') + $QemuArguments) -Log $Log -AllowFailure
    $ParserExit = Invoke-CiCommand $Trace python3 @("$Root/tools/testing/kunit/kunit.py",'parse',$Log) -Log $Parse -AllowFailure
    $Verify = @("$PSScriptRoot/verify-kunit.py",$Log,'--linux',$Root,'--output',"$Evidence/$Tag-kunit.json")
    if ($Pattern) { $Verify += @('--filter',$Pattern,'--expected',"$RequiredCases") }
    if (-not $Pattern -and $env:C2RUST_KUNIT_BASELINE) { $Verify += @('--baseline',$env:C2RUST_KUNIT_BASELINE) }
    $VerifyExit = Invoke-CiCommand $Trace python3 $Verify -Log "$Evidence/$Tag-verification.log" -AllowFailure
    Write-CiQemuTraceReport $Trace $Tag
    Get-Content -LiteralPath $Parse | Select-String 'Testing complete[.] Ran' | Write-Host
    Write-CiEvent $Trace 'guest_outcome' @{
        variant = $Variant; filter = $Pattern; tag = $Tag; cpu = $Cpu
        qemu_exit = $BootExit; parser_exit = $ParserExit; verifier_exit = $VerifyExit
        transcript = "$Tag.ktap"; results = "$Tag-kunit.json"
    }
    if ($BootExit -ne 0 -or $ParserExit -ne 0 -or $VerifyExit -ne 0) {
        throw "$Tag guest failed (QEMU $BootExit, KUnit parser $ParserExit, verifier $VerifyExit). See $Tag.ktap and $Tag-verification.log."
    }
}

function Invoke-KUnitPair([string] $Suffix, [string] $Pattern, [int] $Cases, [string] $Label) {
    $GuestErrors = foreach ($Variant in @('native','mixed')) {
        Set-CiPhase $Trace "kunit-$Label-$Variant"
        try { Boot-KUnit $Variant $Suffix $Pattern $Cases } catch {
            if (-not $Trace.FailurePhase) { $Trace.FailurePhase = $Trace.Phase }
            Write-CiEvent $Trace 'guest_failure' @{ variant = $Variant; message = $_.Exception.Message }
            Complete-CiPhase $Trace 'failed'
            $_.Exception.Message
        }
    }
    if ($GuestErrors) { throw ($GuestErrors -join "`n") }
    Set-CiPhase $Trace "kunit-$Label-parity"
    $Parity = @("$PSScriptRoot/compare-original-ktap.py",
        "$Evidence/native$Suffix-kunit.json", "$Evidence/mixed$Suffix-kunit.json")
    $ParityExit = Invoke-CiCommand $Trace python3 $Parity -Log "$Evidence/ktap-$Label-parity.log" -AllowFailure
    if ($ParityExit -eq 0) { return }
    if (-not $Pattern) {
        $Trace.FailurePhase = $Trace.Phase
        Complete-CiPhase $Trace 'failed'
        Set-CiPhase $Trace 'kunit-unfiltered-native-control'
        try {
            Boot-KUnit 'native' '-all-repeat' '' 0
            $Replay = @("$PSScriptRoot/compare-original-ktap.py","$Evidence/native-all-kunit.json",
                "$Evidence/native-all-repeat-kunit.json")
            $RepeatExit = Invoke-CiCommand $Trace python3 $Replay -Log "$Evidence/ktap-unfiltered-native-control.log" -AllowFailure
            Write-CiEvent $Trace 'native_replay' @{ parity_exit = $RepeatExit; reason = 'unfiltered divergence' }
            Complete-CiPhase $Trace 'passed'
        } catch {
            Write-CiEvent $Trace 'native_replay_failed' @{ message = $_.Exception.Message }
            Complete-CiPhase $Trace 'failed'
        }
    }
    throw "KUnit $Label parity failed. See ktap-$Label-parity.log."
}

Invoke-KUnitPair '' $Filter $Expected 'focused'
Set-CiPhase $Trace 'original-profile-oracles'
if ($Suite -eq 'curve25519') {
    foreach ($Variant in @('native','mixed')) {
        $Coverage = Get-Content -Raw -LiteralPath "$Evidence/$Variant-trace-coverage.json" | ConvertFrom-Json
        $Multiply = @($Coverage.symbols | Where-Object mulx -GT 0)
        $Carry = @($Coverage.symbols | Where-Object adcx_adox -GT 0)
        if (-not $Multiply.Count -or -not $Carry.Count) {
            throw "$Variant Curve25519 execution trace is missing expected MULX or ADX instructions"
        }
    }
}
if ($Suite -eq 'workqueue-ww-mutex') {
    $Reports = @{}
    $StressPattern = 'stress \(stress_[a-z_]+\) failed with -?[0-9]+'
    foreach ($Variant in @('native','mixed')) {
        $Report = [ordered]@{ variant = $Variant; status = 'failed'; stress_failures = @(); error = $null }
        try {
            $Init = @(Invoke-Checked nm @('--defined-only',"$Evidence/$Variant.vmlinux") |
                Select-String -CaseSensitive -Pattern '^([0-9a-f]+) [tT] test_ww_mutex_init$')
            if ($Init.Count -ne 1) { throw "Expected one linked test_ww_mutex_init for $Variant" }
            $Addr = $Init[0].Matches[0].Groups[1].Value
            $Log = "$Evidence/$Variant.ktap"
            Assert-Match $Log "(calling\s+0x${Addr}\s+@|calling\s+test_ww_mutex_init\b)"
            Assert-Match $Log "(initcall\s+0x${Addr}\s+returned 0 after|initcall\s+test_ww_mutex_init\S*\s+returned 0 after)"
            Assert-Match $Log 'Beginning ww \(wound\) mutex selftests'
            Assert-Match $Log 'Beginning ww \(die\) mutex selftests'
            Assert-Match $Log 'All ww mutex selftests passed\s*$'
            $Report.stress_failures = @(Select-String -CaseSensitive -LiteralPath $Log -Pattern $StressPattern |
                ForEach-Object Line)
            if ($Report.stress_failures.Count) {
                $Report.stress_failures | Set-Content -LiteralPath "$Evidence/$Variant-ww-stress-failure.log"
                throw "$Variant original ww_mutex stress failed despite its aggregate success banner"
            }
            $Report.status = 'passed'
        } catch { $Report.error = $_.Exception.Message }
        $Reports[$Variant] = $Report
    }
    if ($Reports.native.stress_failures.Count) {
        try {
            Boot-KUnit 'native' '-mutex-repeat' 'exec' 1
            $StressReplay = @(Select-String -CaseSensitive -LiteralPath "$Evidence/native-mutex-repeat.ktap" -Pattern $StressPattern |
                ForEach-Object Line)
            $Reports.native_replay = @{ status = 'completed'; stress_failures = $StressReplay }
        } catch { $Reports.native_replay = @{ status = 'failed'; error = $_.Exception.Message } }
    }
    Write-CiJson "$Evidence/mutex-oracle.json" $Reports
    Write-CiEvent $Trace 'mutex_oracle' $Reports
    $OracleFailures = @(@('native','mixed') | ForEach-Object { if ($Reports[$_].error) { $Reports[$_].error } })
    if ($OracleFailures.Count) { throw ($OracleFailures -join [Environment]::NewLine) }
    'The original wound and wait-die mutex classes passed in both images.' |
        Set-Content -LiteralPath "$Evidence/ww-mutex-parity.log"
}
if ($Suite -eq 'hexdump-builtin') {
    foreach ($Variant in @('native','mixed')) {
        Assert-Match "$Evidence/$Variant.ktap" 'test_hexdump: all 1184 tests passed\s*$'
        if (Select-String -Quiet -LiteralPath "$Evidence/$Variant.ktap" -Pattern 'test_hexdump: failed') {
            throw "Original hexdump test failed on the $Variant image"
        }
    }
    'Original built-in hexdump: 1184 checks passed on both images.' |
        Tee-Object -FilePath "$Evidence/hexdump-parity.log"
}
if ($Suite -in @('bitmap-builtin','bitmap-str-builtin')) {
    foreach ($Variant in @('native','mixed')) {
        Assert-Match "$Evidence/$Variant.ktap" 'test_bitmap: all 391544 tests passed\s*$'
        if (Select-String -Quiet -LiteralPath "$Evidence/$Variant.ktap" -Pattern 'test_bitmap:.*failed') {
            throw "Original bitmap test failed on the $Variant image"
        }
    }
    'Original built-in bitmap: 391544 checks passed on both images.' |
        Tee-Object -FilePath "$Evidence/bitmap-parity.log"
}
if ($Suite -eq 'kstrtox-builtin') {
    foreach ($Variant in @('native','mixed')) {
        # The base configuration omits KALLSYMS. Use the linked init
        # address from each image to prove the original test ran to completion.
        $Init = @(Invoke-Checked nm @('--defined-only',"$Evidence/$Variant.vmlinux") |
            Select-String -Pattern '^([0-9a-f]+) [tT] test_kstrtox_init$')
        if ($Init.Count -ne 1) { throw "Expected one linked test_kstrtox_init for $Variant" }
        $Addr = $Init[0].Matches[0].Groups[1].Value
        "test_kstrtox_init $Variant address: 0x$Addr" | Write-Host
        Assert-Match "$Evidence/$Variant.ktap" "calling\s+0x${Addr}\s+@"
        Assert-Match "$Evidence/$Variant.ktap" "initcall 0x${Addr} returned -22 after"
        if (Select-String -Quiet -LiteralPath "$Evidence/$Variant.ktap" -Pattern 'WARNING:|Kernel panic') {
            throw "Original kstrtox failed or produced an unexpected warning on the $Variant image"
        }
    }
    $OriginalTests = Get-Content -Raw -LiteralPath "$Root/lib/test-kstrtox.c"
    $Tables = [regex]::Matches($OriginalTests, '(?ms)^\s*static DEFINE_TEST_(?:OK|FAIL)\([^\r\n]*\) = \{\r?\n(.*?)^\s*\};')
    $Vectors = 0
    foreach ($Table in $Tables) {
        $Vectors += [regex]::Matches($Table.Groups[1].Value, '(?m)^\s*\{').Count
    }
    if ($Tables.Count -ne 24 -or $Vectors -ne 591) {
        throw 'Original kstrtox test table inventory does not match the pinned source'
    }
    "Original built-in kstrtox: $Vectors vectors across $($Tables.Count) groups completed without a WARN on both images." |
        Tee-Object -FilePath "$Evidence/kstrtox-parity.log"
}
if ($Suite -in @('xarray-builtin','xarray-multi-builtin')) {
    $Counts = @()
    foreach ($Variant in @('native','mixed')) {
        $Summary = @(Select-String -LiteralPath "$Evidence/$Variant.ktap" -Pattern 'XArray: (\d+) of (\d+) tests passed\s*$')
        if ($Summary.Count -ne 1) { throw "Original XArray summary missing or ambiguous on $Variant" }
        $Pass = [long]$Summary[0].Matches[0].Groups[1].Value
        $Total = [long]$Summary[0].Matches[0].Groups[2].Value
        if (($Suite -eq 'xarray-builtin' -and $Pass -ne 6782383) -or
            ($Suite -eq 'xarray-multi-builtin' -and $Pass -ne 158825700) -or $Pass -ne $Total) { throw "Original XArray failed on $Variant" }
        $Counts += $Pass
    }
    if ($Counts[0] -ne $Counts[1]) { throw 'Original XArray native and mixed counts differ' }
    "Original built-in XArray: $($Counts[0]) tests passed on both images." |
        Tee-Object -FilePath "$Evidence/xarray-parity.log"
}
if ($Suite -eq 'rbtree-builtin') {
    foreach ($Variant in @('native','mixed')) {
        $Init = @(Invoke-Checked nm @('--defined-only',"$Evidence/$Variant.vmlinux") |
            Select-String -Pattern '^([0-9a-f]+) [tT] rbtree_test_init$')
        if ($Init.Count -ne 1) { throw "Expected one linked rbtree_test_init for $Variant" }
        $Addr = $Init[0].Matches[0].Groups[1].Value
        Assert-Match "$Evidence/$Variant.ktap" "calling\s+0x${Addr}\s+@"
        Assert-Match "$Evidence/$Variant.ktap" "initcall 0x${Addr} returned -11 after"
        Assert-Match "$Evidence/$Variant.ktap" 'augmented rbtree testing'
        if (Select-String -Quiet -LiteralPath "$Evidence/$Variant.ktap" -Pattern 'WARNING:|Kernel panic') {
            throw "Original red-black tree suite warned on the $Variant image"
        }
    }
    'Original built-in red-black tree: basic and augmented checks completed without a WARN on both images.' |
        Tee-Object -FilePath "$Evidence/rbtree-parity.log"
}
if ($Suite -eq 'interval-tree-builtin') {
    foreach ($Variant in @('native','mixed')) {
        $Init = @(Invoke-Checked nm @('--defined-only',"$Evidence/$Variant.vmlinux") |
            Select-String -Pattern '^([0-9a-f]+) [tT] interval_tree_test_init$')
        if ($Init.Count -ne 1) { throw "Expected one linked interval_tree_test_init for $Variant" }
        $Addr = $Init[0].Matches[0].Groups[1].Value
        Assert-Match "$Evidence/$Variant.ktap" "calling\s+0x${Addr}\s+@"
        Assert-Match "$Evidence/$Variant.ktap" "initcall 0x${Addr} returned -11 after"
        Assert-Match "$Evidence/$Variant.ktap" 'interval tree iteration'
        if (Select-String -Quiet -LiteralPath "$Evidence/$Variant.ktap" -Pattern 'WARNING:|Kernel panic') {
            throw "Original interval tree suite warned on the $Variant image"
        }
    }
    'Original built-in interval tree: default checks completed without a WARN on both images.' |
        Tee-Object -FilePath "$Evidence/interval-tree-parity.log"
}
if ($Suite -eq 'memcat-p-builtin') {
    foreach ($Variant in @('native','mixed')) {
        $Init = @(Invoke-Checked nm @('--defined-only',"$Evidence/$Variant.vmlinux") |
            Select-String -Pattern '^([0-9a-f]+) [tT] test_memcat_p_init$')
        if ($Init.Count -ne 1) { throw "Expected one linked test_memcat_p_init for $Variant" }
        $Addr = $Init[0].Matches[0].Groups[1].Value
        Assert-Match "$Evidence/$Variant.ktap" "calling\s+0x${Addr}\s+@"
        Assert-Match "$Evidence/$Variant.ktap" "initcall 0x${Addr} returned 0 after"
        Assert-Match "$Evidence/$Variant.ktap" 'test_memcat_p: test passed'
        if (Select-String -Quiet -LiteralPath "$Evidence/$Variant.ktap" -Pattern 'test_memcat_p: test failed|WARNING:|Kernel panic') {
            throw "Original memcat_p suite failed on the $Variant image"
        }
    }
    'Original built-in memcat_p: passed on both images.' |
        Tee-Object -FilePath "$Evidence/memcat-p-parity.log"
}
if ($Suite -in @('objagg-builtin','parman-builtin')) {
    $Primary = if ($Suite -eq 'objagg-builtin') { 'test_objagg' } else { 'test_parman' }
    foreach ($Variant in @('native','mixed')) {
        foreach ($Name in @('test_objagg','test_parman')) {
            $Init = @(Invoke-Checked nm @('--defined-only',"$Evidence/$Variant.vmlinux") |
                Select-String -Pattern "^([0-9a-f]+) [tT] ${Name}_init$")
            if ($Init.Count -ne 1) { throw "Expected one linked ${Name}_init for $Variant" }
            $Addr = $Init[0].Matches[0].Groups[1].Value
            Assert-Match "$Evidence/$Variant.ktap" "calling\s+0x${Addr}\s+@"
            Assert-Match "$Evidence/$Variant.ktap" "initcall 0x${Addr} returned 0 after"
        }
        Assert-Match "$Evidence/$Variant.ktap" 'Priority array check successful'
        if (Select-String -Quiet -LiteralPath "$Evidence/$Variant.ktap" -Pattern 'WARNING:|Kernel panic') {
            throw "Original $Primary suite failed on $Variant"
        }
    }
    "Original built-in ${Primary}: passed on both images." |
        Tee-Object -FilePath "$Evidence/container-parity.log"
}
if ($Suite -eq 'cpumask-wide') {
    foreach ($Variant in @('native','mixed')) {
        Assert-Match "$Evidence/$Variant.ktap" 'NR_CPUS:128 nr_cpumask_bits:65 nr_cpu_ids:65(\s|$)'
    }
    'Original cpumask: 6 tests passed with 65 runtime mask bits (128 configured CPUs) on both images.' |
        Tee-Object -FilePath "$Evidence/cpumask-parity.log"
}
if ($ProfileSpec.userspace_selftest -eq 'sysctl') {
    Set-CiPhase $Trace 'userspace-sysctl'
    Assert-Match "$Build/.config" '^CONFIG_TEST_SYSCTL=y$'
    Assert-Match "$Build/.config" '^CONFIG_BLK_DEV_INITRD=y$'
    & "$PSScriptRoot/Run-OriginalSysctl.ps1" -LinuxSource $Root -Evidence $Evidence -Trace $Trace -Symbols $Symbols
}
if ($AdditionalTest) {
    Invoke-KUnitPair '-scanf' 'scanf' 22 'scanf'
}
if ($ProfileSpec.include_unfiltered -and ($Suite -ne 'printf' -or (Value-OrDefault 'C2RUST_RUN_UNFILTERED' '1') -eq '1')) {
    Invoke-KUnitPair '-all' '' 0 'unfiltered'
}

Set-CiPhase $Trace 'evidence-integrity'
Assert-GeneratedUnchanged 'after-tests'

} catch {
    $Failure = $_
    throw
} finally {
    $env:RUSTC_BOOTSTRAP = $PreviousBootstrap
    $env:LC_ALL = $PreviousLocale
    $env:PYTHONDONTWRITEBYTECODE = $PreviousPythonBytecode
    if ($BuildLock) { $BuildLock.Dispose() }
    if ($OwnTrace) {
        Complete-CiTrace $Trace $Failure
        Write-CiSummary $Trace
    }
}
