# Instala o Gandr de verdade num Windows e confere o que ficou no computador.
#
#   pwsh desktop/instalador/testar.ps1 -Instalador novo.exe -Anterior velho.exe [-SemInternet x.exe] [-Capturas pasta]
#
# Mexe no PATH, nos tipos de arquivo e nos programas da conta em que roda: é
# para a máquina descartável do GitHub Actions, não para o computador de alguém.
param(
  [Parameter(Mandatory)][string]$Instalador,
  [Parameter(Mandatory)][string]$Anterior,
  [string]$SemInternet = "",
  [string]$Capturas = "capturas-do-instalador"
)
$ErrorActionPreference = "Stop"
if (-not $env:CI) { throw "só roda no CI: este teste muda o PATH e os programas da conta" }
$Instalador = (Resolve-Path $Instalador).Path
$Anterior = (Resolve-Path $Anterior).Path
New-Item -ItemType Directory -Force $Capturas | Out-Null
$Capturas = (Resolve-Path $Capturas).Path
$dir = "$env:LOCALAPPDATA\Gandr"
$dados = "$env:LOCALAPPDATA\io.github.gabrielandre-math.gandr"
$menu = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Gandr.lnk"
$mesa = [Environment]::GetFolderPath("Desktop") + "\Gandr.lnk"
$chaveApp = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Gandr"
$temp = Join-Path $env:RUNNER_TEMP "gandr teste ção"
New-Item -ItemType Directory -Force $temp | Out-Null

Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @"
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class Janela {
  delegate bool Cada(IntPtr h, IntPtr p);
  [DllImport("user32")] static extern bool EnumWindows(Cada c, IntPtr p);
  [DllImport("user32")] static extern bool EnumChildWindows(IntPtr h, Cada c, IntPtr p);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32")] public static extern bool IsWindowEnabled(IntPtr h);
  [DllImport("user32")] static extern IntPtr GetDlgItem(IntPtr h, int id);
  [DllImport("user32")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32")] static extern IntPtr SendMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32")] public static extern bool SetWindowPos(IntPtr h, IntPtr d, int x, int y, int l, int a, uint f);
  [DllImport("dwmapi")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out Ret r, int n);
  [StructLayout(LayoutKind.Sequential)] public struct Ret { public int E, C, D, B; }
  static string Texto(IntPtr h) { var s = new StringBuilder(2048); GetWindowTextW(h, s, 2048); return s.ToString(); }
  static string Classe(IntPtr h) { var s = new StringBuilder(256); GetClassNameW(h, s, 256); return s.ToString(); }
  public static IntPtr Achar(string titulo, string classe) {
    IntPtr r = IntPtr.Zero;
    EnumWindows((h, p) => { if (IsWindowVisible(h) && Texto(h).Contains(titulo) && (classe == "" || Classe(h) == classe)) { r = h; return false; } return true; }, IntPtr.Zero);
    return r;
  }
  public static string Tela(IntPtr janela) {
    var v = new List<string>();
    EnumChildWindows(janela, (h, p) => { var t = Texto(h); if (IsWindowVisible(h) && t.Trim() != "") v.Add(t.Replace("\r\n", " ").Replace("&", "").Trim()); return true; }, IntPtr.Zero);
    return string.Join(" | ", v);
  }
  public static bool Pronto(IntPtr j, int id) { var b = GetDlgItem(j, id); return b != IntPtr.Zero && IsWindowVisible(b) && IsWindowEnabled(b); }
  public static void Apertar(IntPtr j, int id) { PostMessageW(j, 0x111, (IntPtr)id, GetDlgItem(j, id)); }
  public static bool Marcada(IntPtr janela, string texto) {
    bool r = false;
    EnumChildWindows(janela, (h, p) => { if (IsWindowVisible(h) && Texto(h) == texto) r = SendMessageW(h, 0xF0, IntPtr.Zero, IntPtr.Zero) == (IntPtr)1; return true; }, IntPtr.Zero);
    return r;
  }
  public static Ret Borda(IntPtr h) { Ret r; DwmGetWindowAttribute(h, 9, out r, 16); return r; }
}
public static class Tipos {
  [DllImport("shlwapi", CharSet=CharSet.Unicode)] static extern int AssocQueryStringW(int f, int s, string a, string e, StringBuilder o, ref int n);
  public static string Comando(string ext) { int n = 1024; var s = new StringBuilder(n); return AssocQueryStringW(0, 1, ext, "open", s, ref n) == 0 ? s.ToString() : ""; }
}
"@

$script:falhas = 0
function Conferir([string]$nome, [bool]$ok, [string]$detalhe = "") {
  if ($ok) { Write-Host "ok     $nome" } else { $script:falhas++; Write-Host "::error::FALHOU $nome $detalhe" }
}
function Etapa([string]$t) { Write-Host "`n== $t" }

function PathCru {
  $k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment")
  $v = $k.GetValue("Path", $null, "DoNotExpandEnvironmentNames")
  $t = if ($null -ne $v) { $k.GetValueKind("Path") } else { "" }
  $k.Close(); return @{ valor = $v; tipo = "$t" }
}
function PorPath($valor, $tipo) {
  $k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
  if ($null -eq $valor) { $k.DeleteValue("Path", $false) } else { $k.SetValue("Path", $valor, $tipo) }
  $k.Close()
}
function Classe([string]$c) { return (Get-ItemProperty -LiteralPath "HKCU:\Software\Classes\$c" -ErrorAction SilentlyContinue).'(default)' }

# Um terminal novo: as variáveis vêm do registro, e não deste processo.
function NoTerminal([string]$comando, [string]$pasta = $temp) {
  $p = [Diagnostics.ProcessStartInfo]::new("cmd.exe", "/d /c chcp 65001 >nul & $comando")
  $p.UseShellExecute = $false; $p.RedirectStandardOutput = $true; $p.RedirectStandardError = $true
  $p.StandardOutputEncoding = [Text.Encoding]::UTF8; $p.WorkingDirectory = $pasta
  $p.Environment["Path"] = [Environment]::GetEnvironmentVariable("Path", "Machine") + ";" + [Environment]::GetEnvironmentVariable("Path", "User")
  $r = [Diagnostics.Process]::Start($p); $s = $r.StandardOutput.ReadToEnd() + $r.StandardError.ReadToEnd(); $r.WaitForExit()
  return $s.Trim()
}

function Esperar([scriptblock]$ate, [int]$segundos = 60) {
  $fim = (Get-Date).AddSeconds($segundos)
  while ((Get-Date) -lt $fim) { $r = & $ate; if ($r) { return $r }; Start-Sleep -Milliseconds 100 }
  return $null
}
function Fotografar($janela, [string]$nome) {
  [Janela]::SetWindowPos($janela, [IntPtr](-1), 40, 30, 0, 0, 0x41) | Out-Null
  [Janela]::SetForegroundWindow($janela) | Out-Null
  Start-Sleep -Milliseconds 350
  $r = [Janela]::Borda($janela); $l = $r.D - $r.E; $a = $r.B - $r.C
  if ($l -le 0) { Write-Host "sem borda para $nome"; return }
  $b = [Drawing.Bitmap]::new($l, $a); $g = [Drawing.Graphics]::FromImage($b)
  $g.CopyFromScreen($r.E, $r.C, 0, 0, $b.Size); $b.Save("$Capturas\$nome.png"); $g.Dispose(); $b.Dispose()
  [Janela]::SetWindowPos($janela, [IntPtr](-2), 0, 0, 0, 0, 0x43) | Out-Null
}
# Espera a tela que tem o texto, fotografa e devolve a janela.
function Tela([string]$titulo, [string]$texto, [string]$nome, [int]$segundos = 60) {
  $j = Esperar { $h = [Janela]::Achar($titulo, "#32770"); if ($h -ne [IntPtr]::Zero -and [Janela]::Tela($h).Contains($texto)) { $h } } $segundos
  if (-not $j) {
    $h = [Janela]::Achar($titulo, ""); $t = if ($h -ne [IntPtr]::Zero) { [Janela]::Tela($h); Fotografar $h "$nome-errada" } else { "sem janela" }
    Conferir "tela $nome" $false "esperava '$texto', veio: $t"; throw "a tela $nome não apareceu"
  }
  Fotografar $j $nome
  Conferir "tela $nome" $true
  Write-Host "       $([Janela]::Tela($j))"
  return $j
}
# O que o leitor de tela acha na janela do app: é por ele que o teste vê a página.
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
function TemNaJanela($janela, [string]$nome) {
  try {
    $raiz = [Windows.Automation.AutomationElement]::FromHandle($janela)
    $c = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, $nome)
    return $null -ne $raiz.FindFirst("Descendants", $c)
  } catch { return $false }
}
function NomesNaJanela($janela) {
  try {
    $raiz = [Windows.Automation.AutomationElement]::FromHandle($janela)
    $nomes = $raiz.FindAll("Descendants", [Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current.Name } | Where-Object { $_ } | Select-Object -Unique -First 60
    return "[$($raiz.Current.Name)] " + ($nomes -join " | ")
  } catch { return "não deu para ler ($_)" }
}
function JanelaPrincipal { $p = Get-Process gandr-ide -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1; if ($p) { $p.MainWindowHandle } }
# Espera a janela e o editor pronto dentro dela, e fotografa.
function JanelaDoApp([string]$nome, [string]$texto = "Executar") {
  $j = Esperar { JanelaPrincipal } 60
  Conferir "o app abriu ($nome)" ([bool]$j)
  if (-not $j) { return }
  $relogio = [Diagnostics.Stopwatch]::StartNew()
  # A primeira janela que o Windows aponta pode ser uma interna, invisível: pergunta de novo a cada volta.
  $pronto = Esperar { $a = JanelaPrincipal; $a -and (TemNaJanela $a "Executar") -and (TemNaJanela $a $texto) } 60
  $agora = JanelaPrincipal; if ($agora) { if ($agora -ne $j) { Write-Host "       a janela trocou de $j para $agora" }; $j = $agora }
  if (-not $pronto) { Write-Host "       na janela: $(NomesNaJanela $j)" }
  Conferir "o editor apareceu, com '$texto' ($nome)" ([bool]$pronto)
  Write-Host "       editor pronto em $([math]::Round($relogio.Elapsed.TotalSeconds, 1)) s"
  Start-Sleep 2; Fotografar $j $nome
}
function FecharApp { Get-Process gandr-ide -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1 }
function Rodar([string]$exe, [string]$opcoes) { return (Start-Process $exe -ArgumentList $opcoes -Wait -PassThru).ExitCode }
# O desinstalador se copia para a pasta temporária e sai; o trabalho segue na cópia.
function DesinstalarQuieto { Rodar "$dir\uninstall.exe" "/S" | Out-Null; Esperar { -not (Test-Path $dir) } 60 | Out-Null }

function ConferirInstalado([string]$onde, $antes) {
  Conferir "$onde`: app, comando e desinstalador na pasta" ((Test-Path "$dir\gandr-ide.exe") -and (Test-Path "$dir\bin\gandr.exe") -and (Test-Path "$dir\uninstall.exe"))
  $p = PathCru
  $sep = if ("$($antes.valor)" -eq "" -or "$($antes.valor)".EndsWith(";")) { "" } else { ";" }
  Conferir "$onde`: PATH inteiro, com a pasta no fim" ($p.valor -ceq "$($antes.valor)$sep$dir\bin") "ficou com $("$($p.valor)".Length) caracteres"
  Conferir "$onde`: PATH com o mesmo tipo" ($p.tipo -eq $(if ($antes.tipo) { $antes.tipo } else { "ExpandString" })) $p.tipo
  Conferir "$onde`: atalho no menu Iniciar" (Test-Path $menu)
  Conferir "$onde`: .gandr abre no Gandr" ([Tipos]::Comando(".gandr").Contains("gandr-ide.exe")) ([Tipos]::Comando(".gandr"))
  $s = NoTerminal "gandr ola.gandr"
  Conferir "$onde`: comando gandr num terminal novo" ($s -eq "Olá, 4") $s
}
function ConferirLimpo([string]$onde, $antes) {
  Conferir "$onde`: a pasta saiu" (-not (Test-Path $dir)) "$(Get-ChildItem -Recurse $dir -ErrorAction SilentlyContinue)"
  $p = PathCru
  # um ";" sobrando no fim não muda nada, e some junto com a pasta do Gandr
  Conferir "$onde`: PATH igual ao de antes" (("$($p.valor)".TrimEnd(";") -ceq "$($antes.valor)".TrimEnd(";")) -and ($p.tipo -eq $antes.tipo)) "$("$($p.valor)".Length) e $("$($antes.valor)".Length) caracteres"
  Conferir "$onde`: atalhos saíram" (-not (Test-Path $menu) -and -not (Test-Path $mesa))
  Conferir "$onde`: sem registro do programa" (-not (Test-Path $chaveApp))
  $sobra = @(Get-ChildItem HKCU:\Software\Classes | Where-Object PSChildName -match '^(Gandr\.|gandr$|\.gandr$|\.por$)') + @(Get-ChildItem HKCU:\Software | Where-Object PSChildName -match 'Gabriel|Gandr')
  Conferir "$onde`: sem tipo de arquivo nem chave sobrando" ($sobra.Count -eq 0) "$sobra"
}

Set-Content "$temp\ola.gandr" 'escreva("Olá,", 2 + 2);' -Encoding utf8NoBOM
$original = PathCru

try {
  Etapa "Instalação silenciosa, com um PATH longo e o .alg de outro programa"
  $longo = "%USERPROFILE%\ferramentas;" + ((1..90 | ForEach-Object { "C:\Programas da faculdade\pasta numero $_" }) -join ";")
  PorPath $longo "ExpandString"; $antes = PathCru
  Write-Host "PATH do usuário com $($longo.Length) caracteres"
  New-Item -Force HKCU:\Software\Classes\.alg -Value "VisuAlg.Arquivo" | Out-Null
  New-Item -Force HKCU:\Software\Classes\VisuAlg.Arquivo\shell\open\command -Value 'notepad.exe "%1"' | Out-Null
  Conferir ".alg era do outro programa" ([Tipos]::Comando(".alg").Contains("notepad")) ([Tipos]::Comando(".alg"))
  Conferir "instalou sem perguntar" ((Rodar $Instalador "/S") -eq 0)
  ConferirInstalado "silenciosa" $antes
  Conferir "silenciosa: atalho na área de trabalho" (Test-Path $mesa)
  Conferir ".alg continua no outro programa" ((Classe ".alg") -eq "VisuAlg.Arquivo" -and [Tipos]::Comando(".alg").Contains("notepad")) ([Tipos]::Comando(".alg"))
  Conferir "nada do Gandr no .alg do outro programa" (-not (Test-Path HKCU:\Software\Classes\.alg\OpenWithProgids))
  Conferir ".por, que estava livre, abre no Gandr" ([Tipos]::Comando(".por").Contains("gandr-ide.exe"))

  Etapa "Dois cliques num .gandr"
  Start-Process "$temp\ola.gandr"
  JanelaDoApp "10-dois-cliques-no-arquivo" "ola.gandr"

  Etapa "Link do editor web, com o app aberto"
  Conferir "o link gandr:// chama o Gandr" ("$(Classe "gandr\shell\open\command")".Contains("gandr-ide.exe")) "$(Classe "gandr\shell\open\command")"
  Start-Process "gandr://abrir?p=dZcnBCkBAEAbgV5n-EzUpSmnk5i2sw4S00diW9iLvrlxdv-9GgpQMg6A_aPe2gREgCNHb5IPuxao2RzAUcv9YkDSSHZee1NFQM1VMzdg6W84pLkmz7_LWGZ7nBQ&assistir=1"
  # com a pergunta aberta, o leitor de tela só vê ela
  $j = Esperar { $a = JanelaPrincipal; if ($a -and (TemNaJanela $a "Programa aberto pelo link")) { $a } } 30
  Conferir "o app pergunta antes de rodar o programa do link" ([bool]$j) "$(NomesNaJanela (JanelaPrincipal))"
  if ($j) { Start-Sleep 1; Fotografar $j "11-programa-do-link" }
  Conferir "o link abre na janela que já existia" (@(Get-Process gandr-ide).Count -eq 1) "$(@(Get-Process gandr-ide).Count) processos"
  FecharApp
  Conferir "o app guardou dados na conta" (Test-Path $dados)

  Etapa "Instalar de novo por cima e desinstalar"
  Conferir "instalou por cima" ((Rodar $Instalador "/S") -eq 0)
  ConferirInstalado "por cima" $antes
  DesinstalarQuieto
  ConferirLimpo "desinstalado" $antes
  Conferir ".alg voltou inteiro para o outro programa" ((Classe ".alg") -eq "VisuAlg.Arquivo" -and -not (Test-Path HKCU:\Software\Classes\.alg\OpenWithProgids))
  Conferir "programas e preferências continuam" (Test-Path $dados)
  Remove-Item -Recurse HKCU:\Software\Classes\.alg, HKCU:\Software\Classes\VisuAlg.Arquivo

  Etapa "Outros formatos de PATH"
  foreach ($c in @(@($null, ""), @("C:\so uma", "String"), @("C:\a;C:\b;", "ExpandString"))) {
    PorPath $c[0] $c[1]; $a = PathCru
    Rodar $Instalador "/S" | Out-Null
    ConferirInstalado "PATH '$($c[0])'" $a
    DesinstalarQuieto
    ConferirLimpo "PATH '$($c[0])'" $a
  }

  Etapa "Trocar de pasta ao atualizar"
  PorPath $longo "ExpandString"; $antes = PathCru
  Rodar $Anterior "/S" | Out-Null
  $outra = "$env:LOCALAPPDATA\Outra pasta\Gandr"
  Rodar $Instalador "/S /D=$outra" | Out-Null
  Conferir "a cópia antiga saiu" (-not (Test-Path $dir))
  Conferir "o PATH só tem a pasta nova" ((PathCru).valor -ceq "$longo;$outra\bin")
  Rodar "$outra\uninstall.exe" "/S" | Out-Null; Esperar { -not (Test-Path $outra) } 60 | Out-Null
  ConferirLimpo "outra pasta" $antes

  Etapa "Assistente, do zero"
  Start-Process $Instalador
  $t = "Gandr"
  $j = Tela $t "Bem-vindo" "01-boas-vindas"; [Janela]::Apertar($j, 1)
  $j = Tela $t "Procurar" "02-pasta"; [Janela]::Apertar($j, 1)
  $j = Tela $t "Instalando" "03-progresso"
  $j = Tela $t "está instalado" "04-conclusao" 180
  Conferir "Iniciar o Gandr vem marcado" ([Janela]::Marcada($j, "Iniciar o Gandr"))
  Conferir "atalho na área de trabalho vem marcado" ([Janela]::Marcada($j, "Criar atalho na área de trabalho"))
  [Janela]::Apertar($j, 1)
  JanelaDoApp "05-gandr-aberto"
  ConferirInstalado "assistente" $antes
  Conferir "assistente: atalho na área de trabalho" (Test-Path $mesa)
  Conferir ".alg, agora livre, abre no Gandr" ([Tipos]::Comando(".alg").Contains("gandr-ide.exe"))

  Etapa "Assistente, atualizando com o app aberto"
  FecharApp; DesinstalarQuieto
  Rodar $Anterior "/S" | Out-Null
  Start-Process "$dir\gandr-ide.exe"; Esperar { Get-Process gandr-ide -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 } | Out-Null
  Start-Sleep 3
  Start-Process $Instalador
  $j = Tela "Instalação do Gandr" "Bem-vindo" "06a-boas-vindas"; [Janela]::Apertar($j, 1)
  $j = Tela "Instalação do Gandr" "outra versão" "06-atualizar"
  Conferir "a opção marcada é instalar por cima" ([Janela]::Marcada($j, "Instalar por cima da atual"))
  [Janela]::Apertar($j, 1)
  $j = Tela "Instalação do Gandr" "Procurar" "06b-pasta"; [Janela]::Apertar($j, 1)
  $aviso = Esperar { $h = [Janela]::Achar("Gandr", "#32770"); if ($h -ne [IntPtr]::Zero -and [Janela]::Tela($h).Contains("está aberto")) { $h } } 20
  Conferir "avisa que o Gandr está aberto" ([bool]$aviso)
  if ($aviso) { Fotografar $aviso "07-app-aberto"; [Janela]::Apertar($aviso, 1) }
  $j = Tela "Instalação do Gandr" "está instalado" "08a-conclusao" 180
  [Janela]::Apertar($j, 1)
  JanelaDoApp "08-gandr-atualizado"
  ConferirInstalado "atualizado" $antes
  Conferir "a versão registrada é a nova" ((Get-ItemProperty $chaveApp).DisplayVersion -ne (Get-Item $Anterior).VersionInfo.ProductVersion) (Get-ItemProperty $chaveApp).DisplayVersion
  FecharApp

  Etapa "Desinstalador"
  cmd /c "cmdkey /generic:anthropic.gandr-ide /user:anthropic /pass:teste" | Out-Null
  Start-Process "$dir\uninstall.exe"
  $j = Tela "Desinstala" "Apagar também" "09-desinstalar"
  Conferir "apagar os dados vem desmarcado" (-not [Janela]::Marcada($j, "Apagar também meus programas e preferências"))
  [Janela]::Apertar($j, 1)
  $j = Tela "Desinstala" "Fechar" "09b-desinstalado" 60
  Esperar { [Janela]::Pronto($j, 1) } | Out-Null; [Janela]::Apertar($j, 1)
  Esperar { -not (Test-Path $dir) } | Out-Null
  ConferirLimpo "desinstalador" $antes
  Conferir "programas e preferências continuam" (Test-Path $dados)
  Conferir "chave da IA continua" ("$(cmdkey /list)".Contains("gandr-ide"))

  Etapa "Desinstalar apagando os dados"
  Rodar $Instalador "/S" | Out-Null
  Rodar "$dir\uninstall.exe" "/S /DELETEAPPDATA" | Out-Null; Esperar { -not (Test-Path $dir) } | Out-Null; Start-Sleep 2
  ConferirLimpo "sem dados" $antes
  Conferir "dados apagados" (-not (Test-Path $dados))
  Conferir "chave da IA apagada" (-not "$(cmdkey /list)".Contains("gandr-ide"))

  Etapa "Conta sem administrador, com espaço e acento no nome"
  $nome = "Aluna Conceição"
  $senha = ConvertTo-SecureString ("Aa1!" + [Guid]::NewGuid()) -AsPlainText -Force
  New-LocalUser $nome -Password $senha | Out-Null
  Add-LocalGroupMember -SID "S-1-5-32-545" -Member $nome -ErrorAction SilentlyContinue
  $publica = "C:\Users\Public\gandr"; New-Item -ItemType Directory -Force $publica | Out-Null
  Copy-Item $Instalador "$publica\instalador.exe"; Copy-Item "$temp\ola.gandr" $publica
  icacls $publica /grant "*S-1-5-32-545:(OI)(CI)M" | Out-Null
  @'
$ErrorActionPreference = "Continue"
$r = [ordered]@{}
# O Start-Process passa as variáveis de quem chamou; numa entrada normal estas seriam as da conta.
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$env:USERPROFILE = (Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList\$sid").ProfileImagePath
$env:LOCALAPPDATA = "$env:USERPROFILE\AppData\Local"; $env:APPDATA = "$env:USERPROFILE\AppData\Roaming"
$env:TEMP = $env:TMP = "$env:LOCALAPPDATA\Temp"; New-Item -ItemType Directory -Force $env:TEMP | Out-Null
$r.admin = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole("Administrators")
$r.saida = (Start-Process C:\Users\Public\gandr\instalador.exe "/S" -Wait -PassThru).ExitCode
$casa = $env:LOCALAPPDATA
$r.pasta = Test-Path "$casa\Gandr\gandr-ide.exe"
$env:Path = [Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [Environment]::GetEnvironmentVariable("Path","User")
$r.casa = $casa
$r.path = [Environment]::GetEnvironmentVariable("Path","User")
[Console]::OutputEncoding = [Text.Encoding]::UTF8
try { $r.programa = (& gandr C:\Users\Public\gandr\ola.gandr | Out-String).Trim() } catch { $r.programa = "$_" }
$r | ConvertTo-Json | Set-Content -Encoding UTF8 C:\Users\Public\gandr\resultado.json
'@ | Set-Content -Encoding utf8BOM "$publica\conta.ps1"
  Start-Process powershell.exe -Credential ([pscredential]::new($nome, $senha)) -LoadUserProfile -WorkingDirectory $publica -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File $publica\conta.ps1"
  if (Esperar { Test-Path "$publica\resultado.json" } 180) {
    Start-Sleep 1; $r = Get-Content "$publica\resultado.json" -Raw | ConvertFrom-Json; Write-Host "       $($r | ConvertTo-Json -Compress)"
    Conferir "conta comum: instalou e o comando roda" (-not $r.admin -and $r.saida -eq 0 -and $r.pasta -and $r.programa -eq "Olá, 4" -and $r.casa.Contains($nome))
  } else { Conferir "conta comum: instalou" $false "sem resposta" }

  if ($SemInternet) {
    Etapa "Computador sem WebView2 e sem internet"
    $SemInternet = (Resolve-Path $SemInternet).Path
    $wv = "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
    $inst = Get-ChildItem "${env:ProgramFiles(x86)}\Microsoft\EdgeWebView\Application\*\Installer\setup.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($inst) { Rodar $inst.FullName "--uninstall --msedgewebview --system-level --verbose-logging --force-uninstall" | Out-Null }
    Conferir "o WebView2 saiu do computador" (-not (Get-ItemProperty $wv -ErrorAction SilentlyContinue).pv)
    # Corta a rede de todos os programas, menos a do agente que liga esta máquina
    # ao GitHub: sem ele, o trabalho cairia no meio.
    $agente = @(Get-Process Runner.* -ErrorAction SilentlyContinue) + @(Get-NetTCPConnection -State Established -ErrorAction SilentlyContinue | ForEach-Object { Get-Process -Id $_.OwningProcess -ErrorAction SilentlyContinue }) |
      ForEach-Object Path | Where-Object { $_ -and $_ -match "^[A-Z]:\\" -and $_ -notmatch "\\(pwsh|powershell|svchost)\.exe$|Edge" } | Sort-Object -Unique
    foreach ($exe in $agente) {
      try { New-NetFirewallRule -DisplayName "gandr-agente" -Direction Outbound -Program $exe -Action Allow | Out-Null; Write-Host "       com rede: $exe" }
      catch { Write-Host "       sem regra para $exe ($_)" }
    }
    if (-not (Get-NetFirewallRule -DisplayName "gandr-agente" -ErrorAction SilentlyContinue)) { throw "nenhum programa do agente ganhou a regra; cortar a rede derrubaria o trabalho" }
    try {
      Set-NetFirewallProfile -All -Enabled True -DefaultOutboundAction Block
      $rede = { Test-NetConnection $args[0] -Port 443 -InformationLevel Quiet -WarningAction SilentlyContinue }
      Conferir "o computador está sem internet" (-not (& $rede "go.microsoft.com") -and -not (& $rede "github.com"))
      $relogio = [Diagnostics.Stopwatch]::StartNew()
      # Sem -Wait: ele esperaria também o atualizador do WebView2, que continua aberto.
      $p = Start-Process $SemInternet "/S" -PassThru; $null = $p.Handle
      $acabou = $p.WaitForExit(600000); $s = if ($acabou) { $p.ExitCode } else { "não terminou" }
    } finally {
      Set-NetFirewallProfile -All -DefaultOutboundAction Allow
      Remove-NetFirewallRule -DisplayName "gandr-agente" -ErrorAction SilentlyContinue
    }
    Write-Host "       $([int]$relogio.Elapsed.TotalSeconds) segundos, código $s"
    Conferir "o WebView2 veio junto" ([bool](Get-ItemProperty $wv, "HKCU:\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" -ErrorAction SilentlyContinue).pv)
    ConferirInstalado "sem internet" $antes
    Start-Process "$dir\gandr-ide.exe"
    JanelaDoApp "11-aberto-sem-internet"
    FecharApp; DesinstalarQuieto
  }
} finally {
  FecharApp
  PorPath $original.valor $(if ($original.tipo) { $original.tipo } else { "ExpandString" })
}

Write-Host ""
if ($script:falhas) { Write-Host "$script:falhas conferências falharam"; exit 1 }
Write-Host "tudo certo"
