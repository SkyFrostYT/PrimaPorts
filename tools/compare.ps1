<#
  Compare, sur ce PC, l'ancien collecteur PowerShell (PrimaPorts 1.x) et le collecteur Rust (2.x).
  Utile pour vérifier que rien n'a été perdu en route : appareils, catégories, prises.

  Usage (depuis le dossier du projet, après « cargo build --release -p primaports-core ») :
    powershell -ExecutionPolicy Bypass -File tools\compare.ps1
#>
param(
    [string]$Exe = (Join-Path $PSScriptRoot '..\target\release\primaports-collect.exe')
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8

$t = [Diagnostics.Stopwatch]::StartNew()
$old = (& (Join-Path $PSScriptRoot 'legacy-collector\collect.ps1')) -join '' | ConvertFrom-Json
$oldMs = $t.ElapsedMilliseconds
$t.Restart()
$new = (& $Exe --raw) -join "`n" | ConvertFrom-Json
$newMs = $t.ElapsedMilliseconds

"Ancien collecteur (PowerShell) : $(@($old.devices).Count) appareils, $(@($old.ports).Count) prises, $oldMs ms (démarrage compris)"
"Nouveau collecteur (Rust)      : $(@($new.devices).Count) appareils, $(@($new.ports).Count) prises, $newMs ms (démarrage compris)"

$o = @{}; foreach ($d in $old.devices) { $o[$d.id.ToUpper()] = $d }
$n = @{}; foreach ($d in $new.devices) { $n[$d.id.ToUpper()] = $d }
$diff = 0
foreach ($k in $o.Keys) {
    if (-not $n.ContainsKey($k)) { "  - seulement dans l'ancien : [$($o[$k].category)] $($o[$k].name) ($k)"; $diff++; continue }
    foreach ($f in 'category', 'connection', 'portType', 'portRef', 'speedMbps', 'watts') {
        if ("$($o[$k].$f)" -ne "$($n[$k].$f)") { "  ~ $($o[$k].name) : $f « $($o[$k].$f) » → « $($n[$k].$f) »"; $diff++ }
    }
}
foreach ($k in $n.Keys) { if (-not $o.ContainsKey($k)) { "  + seulement dans le nouveau : [$($n[$k].category)] $($n[$k].name) ($k)"; $diff++ } }
$op = @($old.ports | ForEach-Object { "$($_.id)|$($_.type)|$($_.usb3)" }) | Sort-Object
$np = @($new.ports | ForEach-Object { "$($_.id)|$($_.type)|$($_.usb3)" }) | Sort-Object
if (($op -join ',') -ne ($np -join ',')) { "  ~ prises différentes :"; Compare-Object $op $np | ForEach-Object { "    $($_.SideIndicator) $($_.InputObject)" }; $diff++ }
if ($diff -eq 0) { 'Résultat identique.' } else { "$diff différence(s)." }
