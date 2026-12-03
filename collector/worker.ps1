# Processus PowerShell persistant : chaque ligne "collect" sur stdin produit un instantané JSON
# suivi d'une ligne de fin. Garder le processus chaud évite ~2 s d'initialisation CIM par collecte.
# Une ligne "eject <identifiant en base64>" demande à Windows d'éjecter un disque USB (même format de réponse).
#
# Au démarrage, l'application envoie sur stdin trois lignes en base64 (UTF-8) : Devices.cs,
# UsbTopology.cs puis collect.ps1. Ce code vient de l'archive de l'application, dont Electron vérifie
# l'intégrité : rien n'est relu sur le disque, où un tiers pourrait l'avoir modifié.
$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8

function Read-Source {
    $line = [Console]::In.ReadLine()
    if ($null -eq $line) { throw 'stdin fermé' }
    [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($line))
}
function Write-Answer([string]$Json) {
    [Console]::Out.WriteLine($Json)
    [Console]::Out.WriteLine('<<<END>>>')
    [Console]::Out.Flush()
}
function Format-Error($Message) { '{"error":' + (ConvertTo-Json "$Message" -Compress) + '}' }

$loadError = $null; $collect = $null
try {
    $devicesCs = Read-Source; $usbCs = Read-Source; $collectPs = Read-Source
    # Modules natifs compilés une seule fois par processus
    if (-not ('PrimaPorts.Devices' -as [type])) { Add-Type -TypeDefinition $devicesCs -ErrorAction Stop }
    if (-not ('PrimaPorts.UsbTopology' -as [type])) { Add-Type -TypeDefinition $usbCs -ErrorAction Stop }
    $collect = [ScriptBlock]::Create($collectPs)
} catch { $loadError = "$_" }

while ($true) {
    $line = [Console]::In.ReadLine()
    if ($null -eq $line -or $line -eq 'exit') { break }
    if ($line -eq 'collect') {
        if ($loadError) { $json = Format-Error $loadError }
        else { try { $json = (& $collect) -join '' } catch { $json = Format-Error $_ } }
        Write-Answer $json
    }
    elseif ($line.StartsWith('eject ')) {
        if ($loadError) { $json = Format-Error $loadError }
        else {
            try {
                $id = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($line.Substring(6)))
                $r = [PrimaPorts.Devices]::Eject($id)
                $json = [ordered]@{ code = $r.Code; veto = $r.Veto; vetoName = $r.VetoName } | ConvertTo-Json -Compress
            } catch { $json = Format-Error $_ }
        }
        Write-Answer $json
    }
}
