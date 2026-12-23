; O que o instalador do Windows faz além do modelo do Tauri:
;
;   - textos e imagens das telas;
;   - o comando `gandr` no PATH do usuário;
;   - arquivos .gandr, .alg e .por, sem tirar o .alg e o .por de outro programa;
;   - atualização por cima como opção marcada, e troca de pasta sem sobra;
;   - desinstalação que devolve o PATH e o registro como estavam.
;
; Tudo fica na conta do usuário (HKCU e LOCALAPPDATA): não pede administrador.
; O Tauri inclui este arquivo antes das telas; os NSIS_HOOK_* rodam na hora de
; instalar e de desinstalar.

!define GANDR_PASTA "${__FILEDIR__}"
!define GANDR_IMAGENS "${GANDR_PASTA}\imagens"
!define GANDR_CLASSES "Software\Classes"

; ---------------------------------------------------------------- textos

!define MUI_HEADERIMAGE_RIGHT
!define MUI_WELCOMEPAGE_TITLE "Bem-vindo ao assistente do Gandr"
!define MUI_WELCOMEPAGE_TEXT "Este assistente instala o Gandr no seu computador, com o editor e o comando gandr do terminal.$\r$\n$\r$\nNão precisa de senha de administrador, e não falta configurar nada depois.$\r$\n$\r$\nClique em Próximo para continuar."
!define MUI_DIRECTORYPAGE_TEXT_TOP "O Gandr vai ser instalado nesta pasta. Se não tiver um motivo para trocar, deixe como está e clique em Próximo."
!define MUI_UNCONFIRMPAGE_TEXT_TOP "O Gandr vai sair desta pasta, e o comando gandr sai do terminal. Clique em Desinstalar para começar."
!define MUI_CUSTOMFUNCTION_GUIINIT GandrAoAbrir
!define MUI_CUSTOMFUNCTION_UNGUIINIT un.GandrAoAbrir

; ---------------------------------------------------------------- imagens

; O MUI já pôs na pasta temporária as imagens de 100%. Com a tela em outra
; escala, troca pela do tamanho certo, que chega nítida à janela.
!macro GANDR_IMAGEM TAMANHO LATERAL
  File "/oname=$PLUGINSDIR\modern-header.bmp" "${GANDR_IMAGENS}\cabecalho-${TAMANHO}.bmp"
  !if "${LATERAL}" == "sim"
    File "/oname=$PLUGINSDIR\modern-wizard.bmp" "${GANDR_IMAGENS}\lateral-${TAMANHO}.bmp"
  !endif
!macroend

!macro GANDR_ESCOLHER_IMAGENS LATERAL
  System::Call 'user32::GetDC(p 0) p .r0'
  System::Call 'gdi32::GetDeviceCaps(p r0, i 88) i .r1' ; LOGPIXELSX
  System::Call 'user32::ReleaseDC(p 0, p r0)'
  ${If} $1 > 108
    ${If} $1 >= 180
      !insertmacro GANDR_IMAGEM 200 ${LATERAL}
    ${ElseIf} $1 >= 156
      !insertmacro GANDR_IMAGEM 175 ${LATERAL}
    ${ElseIf} $1 >= 132
      !insertmacro GANDR_IMAGEM 150 ${LATERAL}
    ${Else}
      !insertmacro GANDR_IMAGEM 125 ${LATERAL}
    ${EndIf}
    SetBrandingImage /IMGID=1046 /RESIZETOFIT "$PLUGINSDIR\modern-header.bmp"
  ${EndIf}
!macroend

Function un.GandrAoAbrir
  !insertmacro GANDR_ESCOLHER_IMAGENS nao
FunctionEnd

; ---------------------------------------------------------------- PATH

; Põe ou tira uma pasta do PATH do usuário (HKCU\Environment).
;
; O texto do NSIS tem no máximo 1024 caracteres, e um PATH maior que isso seria
; cortado se passasse por uma variável. Por isso o valor fica o tempo todo na
; memória do Windows, do tamanho que tiver, e guarda o tipo que já tinha.
;
; Entrada: $R9 = a pasta; $R8 = "por" ou "tirar".
!macro GANDR_FUNCAO_PATH UN
Function ${UN}GandrPath
  System::Store S
  ; HKEY_CURRENT_USER, KEY_READ | KEY_WRITE
  System::Call 'advapi32::RegCreateKeyExW(p 0x80000001, w "Environment", i 0, p 0, i 0, i 0x2001F, p 0, *p .r1, p 0) i .r0'
  ${If} $0 <> 0
    Goto fim
  ${EndIf}
  System::Call 'advapi32::RegQueryValueExW(p r1, w "Path", p 0, *i .r2, p 0, *i .r3) i .r0'
  ${If} $0 = 2 ; ainda não existe
    StrCpy $2 2 ; REG_EXPAND_SZ
    StrCpy $3 0
  ${ElseIf} $0 <> 0
    Goto fechar
  ${EndIf}
  ${If} $2 <> 1
  ${AndIf} $2 <> 2
    Goto fechar ; não é texto: melhor não mexer
  ${EndIf}

  StrLen $4 $R9
  IntOp $5 $4 * 2
  IntOp $5 $5 + $3
  IntOp $5 $5 + 32
  System::Alloc $5 ; vem zerada
  Pop $5
  ${If} $5 P= 0
    Goto fechar
  ${EndIf}
  ; Na memória o valor fica entre dois ";", e assim toda pasta, até a primeira
  ; e a última, é ";pasta;".
  System::Call '*$5(&i2 59)'
  IntPtrOp $6 $5 + 2
  ${If} $3 > 0
    System::Call 'advapi32::RegQueryValueExW(p r1, w "Path", p 0, p 0, p r6, *i r3r3) i .r0'
    ${If} $0 <> 0
      Goto liberar
    ${EndIf}
  ${EndIf}
  System::Call 'kernel32::lstrlenW(p r6) i .r8' ; tamanho do valor original
  System::Call 'kernel32::lstrcatW(p r5, w ";") p'
  StrCpy $9 0 ; mudou?

  ${If} $R8 == "por"
    System::Call 'shlwapi::StrStrIW(p r5, w ";$R9;") p .r7'
    ${If} $7 P<> 0
      Goto liberar ; já está lá
    ${EndIf}
    ; tira o ";" que esta função acrescentou
    IntOp $0 $8 * 2
    IntPtrOp $7 $6 + $0
    System::Call '*$7(&i2 0)'
    ; o caractere antes do fim: se já é ";", não precisa de outro
    IntPtrOp $7 $7 - 2
    System::Call '*$7(&i2 .r0)'
    ${If} $0 <> 59
      System::Call 'kernel32::lstrcatW(p r5, w ";") p'
    ${EndIf}
    System::Call 'kernel32::lstrcatW(p r5, w "$R9") p'
    StrCpy $9 1
  ${Else}
    procurar:
    System::Call 'shlwapi::StrStrIW(p r5, w ";$R9;") p .r7'
    ${If} $7 P<> 0
      ; puxa o que vem depois para cima de ";pasta"
      IntOp $0 $4 + 1
      IntOp $0 $0 * 2
      IntPtrOp $0 $7 + $0
      System::Call 'kernel32::lstrlenW(p r0) i .r8'
      IntOp $8 $8 + 1
      IntOp $8 $8 * 2
      System::Call 'ntdll::memmove(p r7, p r0, i r8) p'
      StrCpy $9 1
      Goto procurar
    ${EndIf}
    ${If} $9 = 0
      Goto liberar
    ${EndIf}
    System::Call 'kernel32::lstrlenW(p r5) i .r8'
    ${If} $8 <= 1 ; só havia a pasta do Gandr
      System::Call 'advapi32::RegDeleteValueW(p r1, w "Path") i .r0'
      Goto avisar
    ${EndIf}
    IntOp $0 $8 - 1
    IntOp $0 $0 * 2
    IntPtrOp $7 $5 + $0
    System::Call '*$7(&i2 0)'
  ${EndIf}

  System::Call 'kernel32::lstrlenW(p r6) i .r8'
  IntOp $8 $8 + 1
  IntOp $8 $8 * 2
  System::Call 'advapi32::RegSetValueExW(p r1, w "Path", i 0, i r2, p r6, i r8) i .r0'
  avisar:
  ; Sem este aviso, um terminal novo só veria a mudança depois de sair da conta.
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=3000
  liberar:
  System::Free $5
  fechar:
  System::Call 'advapi32::RegCloseKey(p r1)'
  fim:
  System::Store L
FunctionEnd
!macroend
!insertmacro GANDR_FUNCAO_PATH ""
!insertmacro GANDR_FUNCAO_PATH "un."

!macro GANDR_PATH UN ACAO PASTA
  Push $R8
  Push $R9
  StrCpy $R9 "${PASTA}"
  StrCpy $R8 "${ACAO}"
  Call ${UN}GandrPath
  Pop $R9
  Pop $R8
!macroend

; ---------------------------------------------------------------- arquivos

; Um tipo de arquivo que o Gandr abre com dois cliques. `Gandr.*` é a classe.
!macro GANDR_TIPO EXT CLASSE DESCRICAO
  WriteRegStr HKCU "${GANDR_CLASSES}\${CLASSE}" "" "${DESCRICAO}"
  WriteRegStr HKCU "${GANDR_CLASSES}\${CLASSE}\DefaultIcon" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0"
  WriteRegStr HKCU "${GANDR_CLASSES}\${CLASSE}\shell" "" "open"
  WriteRegStr HKCU "${GANDR_CLASSES}\${CLASSE}\shell\open" "" "Abrir no Gandr"
  WriteRegStr HKCU "${GANDR_CLASSES}\${CLASSE}\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
  WriteRegStr HKCU "${GANDR_CLASSES}\.${EXT}\OpenWithProgids" "${CLASSE}" ""
  WriteRegStr HKCU "${GANDR_CLASSES}\.${EXT}" "" "${CLASSE}"
!macroend

; O .alg e o .por só vão para o Gandr se nenhum outro programa (o VisuAlg, o
; Portugol Studio) cuida deles. Com outro programa, nada é escrito: até entrar na
; lista do "Abrir com" faria o Windows perguntar de novo qual programa usar.
; HKCR junta o que vale para o computador inteiro e o que vale para o usuário.
!macro GANDR_TIPO_SE_LIVRE EXT CLASSE DESCRICAO
  Push $0
  Push $1
  Push $2
  StrCpy $2 ""
  ReadRegStr $0 HKCR ".${EXT}" ""
  ${If} $0 == ""
    StrCpy $1 0
    ${Do}
      ClearErrors
      EnumRegValue $2 HKCR ".${EXT}\OpenWithProgids" $1
      ${If} ${Errors}
        StrCpy $2 "" ; acabou a lista
        ${Break}
      ${EndIf}
      IntOp $1 $1 + 1
    ${LoopWhile} $2 == "${CLASSE}"
  ${ElseIf} $0 != "${CLASSE}"
    StrCpy $2 $0
  ${EndIf}
  ${If} $2 == ""
    !insertmacro GANDR_TIPO ${EXT} ${CLASSE} "${DESCRICAO}"
  ${EndIf}
  ClearErrors
  Pop $2
  Pop $1
  Pop $0
!macroend

!macro GANDR_SOLTAR_TIPO EXT CLASSE
  Push $0
  ReadRegStr $0 HKCU "${GANDR_CLASSES}\.${EXT}" ""
  ${If} $0 == "${CLASSE}"
    DeleteRegValue HKCU "${GANDR_CLASSES}\.${EXT}" ""
  ${EndIf}
  DeleteRegValue HKCU "${GANDR_CLASSES}\.${EXT}\OpenWithProgids" "${CLASSE}"
  DeleteRegKey /ifempty HKCU "${GANDR_CLASSES}\.${EXT}\OpenWithProgids"
  DeleteRegKey /ifempty HKCU "${GANDR_CLASSES}\.${EXT}"
  DeleteRegKey HKCU "${GANDR_CLASSES}\${CLASSE}"
  ClearErrors
  Pop $0
!macroend

; O Explorer relê os ícones e os programas de cada extensão.
!macro GANDR_AVISAR_TIPOS
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

; ---------------------------------------------------------------- telas

; Entra logo antes da tela final, quando as variáveis do modelo já existem.
!macro NSIS_HOOK_PREFINISHPAGE
  ; Terminou de copiar, vai sozinho para a tela final.
  !undef MUI_FINISHPAGE_NOAUTOCLOSE
  !define MUI_FINISHPAGE_TITLE "O Gandr está instalado"
  !define MUI_FINISHPAGE_TEXT "Está tudo configurado. Os arquivos .gandr abrem com dois cliques, e o comando gandr já funciona num terminal novo.$\r$\n$\r$\nClique em Concluir para sair do assistente."
  !define MUI_FINISHPAGE_RUN_TEXT "Iniciar o Gandr"

  Function GandrAoAbrir
    !insertmacro GANDR_ESCOLHER_IMAGENS sim
    ; Com outra versão instalada, a opção marcada é atualizar por cima, e não
    ; desinstalar antes.
    Push $0
    ReadRegStr $0 HKCU "${UNINSTKEY}" "DisplayVersion"
    ${If} $0 != ""
    ${AndIf} $0 != "${VERSION}"
      StrCpy $ReinstallPageCheck 2
    ${EndIf}
    Pop $0
  FunctionEnd
!macroend

; ---------------------------------------------------------------- instalar

!macro NSIS_HOOK_PREINSTALL
  ; Atualizando para outra pasta: a instalação antiga sai antes, senão ficaria
  ; uma cópia sem atalho e sem jeito de desinstalar.
  Call GetPreviousInstallLocation
  ${If} $PreviousInstallDir != ""
  ${AndIf} $PreviousInstallDir != $INSTDIR
  ${AndIf} ${FileExists} "$PreviousInstallDir\uninstall.exe"
    ExecWait '"$PreviousInstallDir\uninstall.exe" /S /UPDATE _?=$PreviousInstallDir'
    Delete "$PreviousInstallDir\uninstall.exe"
    RMDir "$PreviousInstallDir"
  ${EndIf}
  ClearErrors
  ; O Windows não deixa trocar um executável em uso.
  !insertmacro CheckIfAppIsRunning "$INSTDIR\bin\gandr.exe" "${PRODUCTNAME}"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Configurando o comando gandr no terminal..."
  !insertmacro GANDR_PATH "" por "$INSTDIR\bin"

  DetailPrint "Configurando os arquivos .gandr..."
  !insertmacro GANDR_TIPO gandr Gandr.Programa "Programa Gandr"
  !insertmacro GANDR_TIPO_SE_LIVRE alg Gandr.VisuAlg "Algoritmo do VisuAlg"
  !insertmacro GANDR_TIPO_SE_LIVRE por Gandr.Portugol "Programa em Portugol"
  !insertmacro GANDR_AVISAR_TIPOS
!macroend

; ---------------------------------------------------------------- desinstalar

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro CheckIfAppIsRunning "$INSTDIR\bin\gandr.exe" "${PRODUCTNAME}"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  !insertmacro GANDR_PATH "un." tirar "$INSTDIR\bin"
  !insertmacro GANDR_SOLTAR_TIPO gandr Gandr.Programa
  !insertmacro GANDR_SOLTAR_TIPO alg Gandr.VisuAlg
  !insertmacro GANDR_SOLTAR_TIPO por Gandr.Portugol
  !insertmacro GANDR_AVISAR_TIPOS

  ${If} $UpdateMode <> 1
    ; A pasta da instalação, guardada para a próxima versão.
    DeleteRegKey HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"
    ${If} $DeleteAppDataCheckboxState = 1
      Call un.GandrApagarChaves
    ${EndIf}
  ${EndIf}
  ClearErrors
!macroend

; As chaves da ajuda da IA ficam no Gerenciador de Credenciais do Windows, com
; o nome "<serviço>.gandr-ide". Saem só quando o aluno pede para apagar os dados.
Function un.GandrApagarChaves
  System::Store S
  System::Call 'advapi32::CredEnumerateW(p 0, i 0, *i .r1, *p .r2) i .r0'
  ${If} $0 <> 0
    IntOp $1 $1 - 1
    ${ForEach} $3 0 $1 + 1
      IntOp $4 $3 * ${NSIS_PTR_SIZE}
      IntPtrOp $4 $2 + $4
      System::Call '*$4(p .r5)'
      System::Call '*$5(i, i .r6, w .r7)' ; Flags, Type, TargetName
      StrCpy $8 $7 "" -10
      ${If} $8 == ".gandr-ide"
        System::Call 'advapi32::CredDeleteW(w r7, i r6, i 0) i'
      ${EndIf}
    ${Next}
    System::Call 'advapi32::CredFree(p r2)'
  ${EndIf}
  System::Store L
FunctionEnd
