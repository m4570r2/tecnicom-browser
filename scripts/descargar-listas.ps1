$ErrorActionPreference = "Stop"
$base = Join-Path $PSScriptRoot "../src/filterlists"
$lists = [ordered]@{
    "easylist.txt" = "https://easylist.to/easylist/easylist.txt"
    "easyprivacy.txt" = "https://easylist.to/easylist/easyprivacy.txt"
    "annoyances.txt" = "https://secure.fanboy.co.nz/fanboy-annoyance.txt"
}
New-Item -ItemType Directory -Force $base | Out-Null
foreach ($entry in $lists.GetEnumerator()) {
    $dest = Join-Path $base $entry.Key
    $temp = "$dest.download"
    Invoke-WebRequest -Uri $entry.Value -OutFile $temp -TimeoutSec 120
    $lines = @(Get-Content $temp)
    if ($lines.Count -lt 1000 -or $lines[0] -notmatch '^\s*\[Adblock' ) {
        Remove-Item $temp -Force
        throw "Contenido de lista inesperado: $($entry.Key)"
    }
    Move-Item $temp $dest -Force
    Write-Host "$($entry.Key): $($lines.Count) lineas; SHA256 $((Get-FileHash $dest -Algorithm SHA256).Hash)"
}
