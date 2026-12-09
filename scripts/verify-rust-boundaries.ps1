[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$repositoryRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repositoryRoot
try {
    # Each run gets fresh scaffolding; previous recordings remain available locally.
    $probeDirectory = Join-Path 'rust/.bridge-check' ([guid]::NewGuid().ToString('N'))
    $boundaries = @(
        @{ Name = 'history'; Unit = 'packages/core/src/migration-history.ts'; Package = '@jauto/core'; Exports = 1 },
        @{ Name = 'runners'; Unit = 'packages/simulator/src/migration-runners.ts'; Package = '@jauto/simulator'; Exports = 5 }
    )
    foreach ($boundary in $boundaries) {
        $crateDirectory = Join-Path $probeDirectory $boundary.Name
        & rust-anything bridge . $boundary.Unit --kind napi --end-state scaffold --name "$($boundary.Name)-facade-rs" -o $crateDirectory
        if ($LASTEXITCODE -ne 0) { throw "Bridge failed for $($boundary.Unit)" }

        $manifest = Get-Content -LiteralPath (Join-Path $crateDirectory 'rust-anything.json') -Raw | ConvertFrom-Json
        if ($manifest.kind -ne 'napi' -or @($manifest.exports).Count -ne $boundary.Exports -or @($manifest.js_only).Count -ne 0) {
            throw "The bridge did not accept every export of $($boundary.Unit)"
        }

        # The Node wrapper handles pnpm.cmd and separately preserves test failures.
        $testStatusPath = Join-Path (Resolve-Path $crateDirectory).Path 'test-exit-code.txt'
        $testCommand = @('node', (Join-Path $PSScriptRoot 'record-rust-tests.mjs'), $boundary.Package, $testStatusPath)
        $recordArguments = @('record', $crateDirectory, '--count', '0', '--from-tests', '--messages', '--ignore-key-order', '--') +
            $testCommand
        & rust-anything @recordArguments
        if ($LASTEXITCODE -ne 0) { throw "Recording failed for $($boundary.Unit)" }
        if (!(Test-Path -LiteralPath $testStatusPath) -or (Get-Content -LiteralPath $testStatusPath -Raw).Trim() -ne '0') {
            throw "The recorded test suite failed for $($boundary.Package)"
        }

        $cases = @(Get-Content -LiteralPath (Join-Path $crateDirectory 'cases.jsonl') | ForEach-Object { $_ | ConvertFrom-Json })
        foreach ($export in $manifest.exports) {
            $exportCases = @($cases | Where-Object { $_.fn -eq $export.name })
            $successfulCases = @($exportCases | Where-Object { $_.PSObject.Properties.Name -contains 'ok' })
            if ($successfulCases.Count -eq 0) { throw "No successful cases recorded for $($export.name)" }
        }
        Write-Host "Verified $($boundary.Name): $($cases.Count) recorded cases in $crateDirectory"
    }
} finally {
    Pop-Location
}
