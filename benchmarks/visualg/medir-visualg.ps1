# Cronometra programas no VisuAlg: abre o arquivo, manda F9 e espera o fim da execução.
# O fim é detectado quando o processo do VisuAlg fica ocioso (CPU parada) por 1,5 s;
# o tempo vai do F9 que fez a CPU reagir até o último instante de atividade.
# Rodadas em que o programa não chegou a rodar (CPU < 0,3 s) são marcadas como inválidas.
# Uso: powershell -ExecutionPolicy Bypass -File medir-visualg.ps1 -VisuAlg <visualg30.exe>
#      [-Repeticoes 5] [-Programa laco,fibonacci] [-Pasta <pasta dos .alg>] [-Afinidade 0xFFF]
# Sem -Pasta, mede os .alg da pasta do script.
param(
    [Parameter(Mandatory)] [string] $VisuAlg,
    [int] $Repeticoes = 5,
    [string[]] $Programa,
    [string] $Pasta,
    # Máscara de afinidade: 0xFFF = processadores lógicos 0 a 11, os núcleos P do
    # i5-14600KF (12 a 19 são os núcleos E). 0 = deixa o Windows escolher.
    [long] $Afinidade = 0xFFF
)
# No PowerShell 5.1 o $PSScriptRoot fica vazio nos padrões do param; resolve aqui.
$raiz = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $Pasta) { $Pasta = $raiz }

Add-Type -AssemblyName System.Windows.Forms
$shell = New-Object -ComObject WScript.Shell
$ocioso = 1.5

function Enviar-F9($p) {
    $null = $shell.AppActivate($p.Id)
    Start-Sleep -Milliseconds 400
    [System.Windows.Forms.SendKeys]::SendWait('{F9}')
}

$arquivos = Get-ChildItem $Pasta -Filter *.alg | Where-Object { -not $Programa -or $Programa -contains $_.BaseName }
$resultados = foreach ($arq in $arquivos) {
    $validas = 0; $r = 0
    while ($validas -lt $Repeticoes -and $r -lt 2 * $Repeticoes) {
        $r++
        Write-Host "$($arq.BaseName) tentativa $r (validas: $validas de $Repeticoes) ..." -NoNewline
        $p = Start-Process $VisuAlg -ArgumentList "`"$($arq.FullName)`"" -PassThru
        if ($Afinidade -ne 0) {
            $p.ProcessorAffinity = [IntPtr]$Afinidade
            $p.PriorityClass = 'High'
        }
        $null = $p.WaitForInputIdle(15000)
        for ($k = 0; $k -lt 50 -and $p.MainWindowHandle -eq 0; $k++) { Start-Sleep -Milliseconds 200; $p.Refresh() }
        Start-Sleep -Seconds 3                       # deixa o editor carregar o arquivo

        # Manda F9 e confirma que a CPU reagiu; senão tenta de novo (até 3 vezes).
        $iniciou = $false
        for ($tent = 1; $tent -le 3 -and -not $iniciou; $tent++) {
            $p.Refresh(); $cpu0 = $p.TotalProcessorTime
            $sw = [Diagnostics.Stopwatch]::StartNew()
            Enviar-F9 $p
            while ($sw.Elapsed.TotalSeconds -lt 5) {
                Start-Sleep -Milliseconds 100; $p.Refresh()
                if (($p.TotalProcessorTime - $cpu0).TotalMilliseconds -gt 200) { $iniciou = $true; break }
            }
        }

        $ultimoAtivo = 0
        if ($iniciou) {
            $ultimoAtivo = $sw.Elapsed.TotalSeconds
            $antes = $p.TotalProcessorTime
            while ($true) {
                Start-Sleep -Milliseconds 100
                $p.Refresh()
                $agora = $p.TotalProcessorTime
                if (($agora - $antes).TotalMilliseconds -gt 5) { $ultimoAtivo = $sw.Elapsed.TotalSeconds }
                $antes = $agora
                if ($sw.Elapsed.TotalSeconds - $ultimoAtivo -ge $ocioso) { break }
                if ($sw.Elapsed.TotalMinutes -gt 30) { Write-Warning "$($arq.Name): passou de 30 min"; break }
            }
        }
        $p.Refresh()
        $cpu = ($p.TotalProcessorTime - $cpu0).TotalSeconds
        $valida = $iniciou -and $cpu -ge 0.3
        if ($valida) { $validas++ }
        Write-Host $(if ($valida) { " {0:N2} s" -f $ultimoAtivo } else { " INVALIDA (o programa nao rodou)" })
        [pscustomobject]@{
            Programa = $arq.BaseName; Rodada = $r
            Parede_s = [math]::Round($ultimoAtivo, 2)
            CPU_s    = [math]::Round($cpu, 2)
            Valida   = $valida
            Afinidade = '0x{0:X}' -f $Afinidade
        }
        Stop-Process $p -Force   # fecha sem salvar; os .alg não são alterados
        Start-Sleep -Seconds 1
    }
}
$resultados | Format-Table
$nome = if ($Afinidade -ne 0) { 'resultados-visualg-nucleosP.csv' } else { 'resultados-visualg.csv' }
$csv = Join-Path $raiz $nome
$resultados | Export-Csv $csv -NoTypeInformation -Encoding UTF8
$resultados | Where-Object Valida | Group-Object Programa | ForEach-Object {
    $t = @($_.Group.Parede_s | Sort-Object)
    [pscustomobject]@{ Programa = $_.Name; Validas = $t.Count; Mediana_s = $t[[int][math]::Floor(($t.Count - 1) / 2)] }
} | Format-Table
Write-Host "Resultados gravados em $csv"
