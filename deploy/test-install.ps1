# Installs the release in dist\ from a local server, runs it, and updates it. Only for CI: it changes the user's PATH.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

function Assert($isTrue, $message) {
    if (-not $isTrue) { throw $message }
}

$env:KAIROS_DOWNLOAD = 'http://127.0.0.1:8020'
$server = Start-Process python -ArgumentList '-m', 'http.server', '8020', '--bind', '127.0.0.1', '--directory', 'dist' -PassThru -WindowStyle Hidden
try {
    $tries = 0
    while ($true) {
        try { Invoke-WebRequest -UseBasicParsing "$env:KAIROS_DOWNLOAD/commit.txt" | Out-Null; break }
        catch { if (++$tries -ge 20) { throw }; Start-Sleep -Milliseconds 500 }
    }

    $folder = Join-Path $env:LOCALAPPDATA 'Programs\Kairos'
    Invoke-RestMethod "$env:KAIROS_DOWNLOAD/install.ps1" | Invoke-Expression
    Assert ((Get-Command kairos).Source -eq (Join-Path $folder 'kairos.exe')) 'kairos should be on the PATH'
    Assert (([Environment]::GetEnvironmentVariable('Path', 'User') -split ';') -contains $folder) 'new terminals should find kairos'

    "Budi`nfox`n" | kairos init
    kairos start
    Assert ($LASTEXITCODE -eq 0) 'the agent should start'

    kairos update --yes | Tee-Object -Variable output
    Assert ("$output" -match 'up to date') 'the newest version should not be installed again'

    # Another commit makes the same files count as a new version...
    Set-Content -Encoding ascii dist/commit.txt 'newer'
    kairos update --yes
    Assert ($LASTEXITCODE -eq 0) 'the update should succeed'
    Assert ([bool](Get-Process kairos-background -ErrorAction SilentlyContinue)) 'the agent should run again after an update'

    Set-Content -Encoding ascii dist/kairos-windows.zip.sha256 'wrong'
    $isRefused = $false
    try { Invoke-RestMethod "$env:KAIROS_DOWNLOAD/install.ps1" | Invoke-Expression } catch { $isRefused = $true }
    Assert $isRefused 'a damaged download should be refused'
    Assert ([bool](Get-Process kairos-background -ErrorAction SilentlyContinue)) 'a refused download should leave the agent running'

    kairos stop
    Assert ($LASTEXITCODE -eq 0) 'the agent should stop'
    # The program that watches the agent ends just after it...
    Get-Process kairos-background -ErrorAction SilentlyContinue | Wait-Process -Timeout 10
    Assert (-not (Get-Process kairos-background -ErrorAction SilentlyContinue)) 'nothing should keep running'
}
finally {
    Stop-Process $server
}
