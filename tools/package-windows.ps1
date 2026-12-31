# Assemble a portable Windows x64 release with the embedded assets and notices.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $root
try {
    if (-not ((rustc -vV) -match 'host: x86_64-pc-windows-msvc')) {
        throw 'Run the packaging script on an x64 MSVC Rust host.'
    }
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed.' }
    $metadata = cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed.' }
    $name = 'Medieval-Heroes-Windows-x64'
    $folder = Join-Path $root "dist/$name"
    New-Item -ItemType Directory -Force -Path $folder | Out-Null
    $exe = Join-Path $metadata.target_directory 'release/medieval-heroes.exe'
    Copy-Item -LiteralPath $exe -Destination (Join-Path $folder 'Medieval Heroes.exe')
    foreach ($path in 'LICENSE','docs/rules.md','assets/Cinzel-OFL.txt','assets/heroes/CC0.md','assets/Display-OFL.txt') {
        Copy-Item -LiteralPath $path -Destination $folder
    }
    Copy-Item -LiteralPath 'assets/heroes/README.md' -Destination (Join-Path $folder 'HEROES.md')
    $readme = [IO.File]::ReadAllText((Join-Path $root 'README.md')).Split('## Build from source')[0]
    $readme = $readme.Replace('(docs/rules.md)','(rules.md)')
    [IO.File]::WriteAllText((Join-Path $folder 'README.md'),$readme)
    $out = [System.Text.StringBuilder]::new()
    [void]$out.AppendLine('Medieval Heroes | Windows build dependencies and notices')
    [void]$out.AppendLine('Dependency metadata includes transitive and build-time packages.')
    [void]$out.AppendLine('License texts are grouped by their package names. Identical texts appear once.')
    $texts = [ordered]@{}
    foreach ($pkg in ($metadata.packages | Sort-Object name,version)) {
        if ($pkg.name -eq 'medieval-heroes') { continue }
        $id = "$($pkg.name) $($pkg.version)"
        [void]$out.AppendLine("$id | $($pkg.license) | $($pkg.repository)")
        $dir = Split-Path -Parent $pkg.manifest_path
        $files = @(Get-ChildItem -LiteralPath $dir -File | Where-Object Name -Match '^(copying|license|notice|copyright|unlicense|ofl)')
        if ($pkg.name -eq 'epaint_default_fonts') {
            $files += Get-ChildItem -LiteralPath (Join-Path $dir 'fonts') -Filter '*.txt' -File
        }
        if ($pkg.name -eq 'sdl3-src') {
            $files += Get-Item -LiteralPath (Join-Path $dir 'SDL/LICENSE.txt')
        }
        if (!$files -and $pkg.license -match 'Apache') {
            $wgpu = $metadata.packages | Where-Object name -EQ 'wgpu' | Select-Object -First 1
            $files += Get-Item -LiteralPath (Join-Path (Split-Path -Parent $wgpu.manifest_path) 'LICENSE.APACHE')
        }
        foreach ($file in $files) {
            $content = [IO.File]::ReadAllText($file.FullName).Trim()
            if (!$content) {continue}
            if (!$texts.Contains($content)) { $texts[$content] = [System.Collections.Generic.List[string]]::new() }
            $texts[$content].Add($id)
        }
    }
    foreach ($item in $texts.GetEnumerator()) {
        [void]$out.AppendLine()
        [void]$out.AppendLine(('=' * 72))
        [void]$out.AppendLine(($item.Value -join ', '))
        [void]$out.AppendLine($item.Key)
    }
    [IO.File]::WriteAllText((Join-Path $folder 'THIRD-PARTY.txt'),$out.ToString())
    $archive = Join-Path $root "dist/$name.zip"
    Compress-Archive -LiteralPath $folder -DestinationPath $archive -Force
    Get-Item -LiteralPath $archive
} finally {
    Pop-Location
}
