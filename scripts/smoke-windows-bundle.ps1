param([string]$BundleDirectory = 'target/distribution/windows')
$ErrorActionPreference = 'Stop'
$workspace = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$staging = [IO.Path]::GetFullPath((Join-Path $workspace 'target/installed-smoke'))
if (-not $staging.StartsWith((Join-Path $workspace 'target') + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) { throw 'Invalid staging path' }
New-Item -ItemType Directory -Force -Path $staging | Out-Null
$installers = @(Get-ChildItem -LiteralPath $BundleDirectory -Filter *.msi)
if ($installers.Count -ne 1) { throw 'Expected one MSI installer' }
$extract = Start-Process msiexec.exe -WindowStyle Hidden -Wait -PassThru -ArgumentList @('/a', ('"' + $installers[0].FullName + '"'), '/qn', ('TARGETDIR="' + $staging + '"'))
if ($extract.ExitCode -ne 0) { throw "MSI extraction failed: $($extract.ExitCode)" }
$executables = @(Get-ChildItem -LiteralPath $staging -Recurse -Filter jauto.exe)
if ($executables.Count -ne 1) { throw 'Expected one installed jauto.exe' }
$env:JAUTO_DATA_DIR = Join-Path $staging 'isolated-data'
$app = Start-Process -FilePath $executables[0].FullName -WindowStyle Hidden -PassThru
try {
    Start-Sleep -Seconds 5
    $app.Refresh()
    if ($app.HasExited) { throw "Installed app exited unexpectedly: $($app.ExitCode)" }
    if ($app.MainWindowHandle -eq 0) { throw 'Installed app did not create a window' }
    Write-Output "Installed application started successfully: $($executables[0].FullName)"
} finally {
    if (-not $app.HasExited) { Stop-Process -Id $app.Id }
}
exit 0
