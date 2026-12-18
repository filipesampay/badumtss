; Hooks do instalador NSIS do SFX Board.
; Depois de copiar o app, oferece instalar o VB-CABLE (microfone virtual), que vem
; empacotado em $INSTDIR\vbcable. VB-CABLE é donationware da VB-Audio Software
; (https://vb-cable.com) e pode ser distribuído junto, citando a origem.

!include "x64.nsh"

!macro NSIS_HOOK_POSTINSTALL
  ${If} ${RunningX64}
    ; já instalado? (o driver fica em System32\drivers; desliga o redirecionamento WOW64 para enxergar)
    ${DisableX64FSRedirection}
    ${If} ${FileExists} "$WINDIR\System32\drivers\vbaudio_cable64_win10.sys"
      StrCpy $R9 "1"
    ${Else}
      StrCpy $R9 "0"
    ${EndIf}
    ${EnableX64FSRedirection}

    ${If} $R9 == "0"
    ${AndIf} ${FileExists} "$INSTDIR\vbcable\VBCABLE_Setup_x64.exe"
      MessageBox MB_YESNO|MB_ICONQUESTION "Instalar o VB-CABLE agora?$\r$\n$\r$\nEle cria o microfone virtual que o Discord e os jogos usam para ouvir os efeitos do SFX Board.$\r$\n$\r$\nVB-CABLE é donationware da VB-Audio Software (vb-cable.com). Ao instalar, você aceita a licença dele." /SD IDYES IDNO sfx_vbcable_skip
        DetailPrint "Instalando VB-CABLE..."
        ExecWait '"$INSTDIR\vbcable\VBCABLE_Setup_x64.exe" -i -h' $0
        DetailPrint "VB-CABLE: código de saída $0"
        MessageBox MB_OK|MB_ICONINFORMATION "VB-CABLE instalado. Reinicie o computador para ativar o microfone virtual.$\r$\n$\r$\nDepois, no Discord, escolha CABLE Output como dispositivo de entrada." /SD IDOK
      sfx_vbcable_skip:
    ${EndIf}
  ${EndIf}
!macroend
