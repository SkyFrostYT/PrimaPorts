<#
  Mesure la consommation réelle d'une version de PrimaPorts : mémoire de tous ses processus (moteur web,
  PowerShell… compris) et temps processeur, fenêtre cachée puis fenêtre ouverte.
    pwsh tools/measure.ps1 -Exe target/release/PrimaPorts.exe
#>
param([Parameter(Mandatory)][string]$Exe, [string]$Label = 'PrimaPorts', [int]$Settle = 15, [int]$Idle = 30)
$ErrorActionPreference = 'Stop'

# Processus lancés par l'application (WebView2, PowerShell…), récursivement
function Get-Tree([int]$Root) {
    $all = Get-CimInstance Win32_Process
    $ids = [Collections.Generic.HashSet[int]]::new(); [void]$ids.Add($Root)
    do {
        $added = 0
        foreach ($p in $all) { if ($ids.Contains([int]$p.ParentProcessId) -and $ids.Add([int]$p.ProcessId)) { $added++ } }
    } while ($added)
    @(Get-Process -Id @($ids) -ErrorAction SilentlyContinue)
}
function Measure-Run([string[]]$Arguments, [string]$Name) {
    Get-Process | Where-Object { $_.Path -eq (Resolve-Path $Exe).Path } | Stop-Process -Force -ErrorAction SilentlyContinue
    $p = Start-Process -FilePath $Exe -ArgumentList $Arguments -PassThru
    Start-Sleep -Seconds $Settle
    $cpu0 = (Get-Tree $p.Id | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum
    Start-Sleep -Seconds $Idle
    $tree = Get-Tree $p.Id
    $cpu1 = ($tree | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum
    $priv = ($tree | Measure-Object -Property PrivateMemorySize64 -Sum).Sum / 1MB
    $ws = ($tree | Measure-Object -Property WorkingSet64 -Sum).Sum / 1MB
    '{0,-26} {1,2} processus · mémoire privée {2,6:N1} Mo · mémoire vive {3,6:N1} Mo · processeur {4,5:N0} ms sur {5} s au repos' -f "$Label ($Name)", $tree.Count, $priv, $ws, ($cpu1 - $cpu0), $Idle
    foreach ($t in $tree) { '      {0,-28} {1,6:N1} Mo' -f $t.ProcessName, ($t.WorkingSet64 / 1MB) }
    $tree | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 2
}
Measure-Run @('--hidden') 'cachée'
Measure-Run @() 'fenêtre ouverte'
