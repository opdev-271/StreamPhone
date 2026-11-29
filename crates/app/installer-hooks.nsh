; Lets phones on the local network reach StreamPhone through the Windows
; firewall, so that nothing has to be set up after installing.
;
; The rule is for this program only and for private addresses only, on every
; kind of network: a PC on a network cable is often on a network Windows calls
; "public", where the rule Windows offers by itself does not apply. Adding a
; rule needs administrator rights, so Windows asks once (UAC). Saying no there
; is fine: the Connection tab offers the same thing later.
;
; The name matches what the agent looks for ("StreamPhone <port>").

!define SP_FIREWALL_RULE "StreamPhone 47800"

!macro NSIS_HOOK_POSTINSTALL
  Push $0
  Push $1
  ; Unattended installs must not stop at a question.
  IfSilent sp_firewall_done
  ; Already there (an update): nothing to ask.
  nsExec::ExecToStack 'netsh advfirewall firewall show rule name="${SP_FIREWALL_RULE}"'
  Pop $0
  Pop $1
  StrCmp $0 "0" sp_firewall_done
  ExecShell "runas" "netsh.exe" 'advfirewall firewall add rule name="${SP_FIREWALL_RULE}" dir=in action=allow program="$INSTDIR\${MAINBINARYNAME}.exe" remoteip=10.0.0.0/8,172.16.0.0/12,192.168.0.0/16 profile=any' SW_HIDE
  sp_firewall_done:
  Pop $1
  Pop $0
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Push $0
  Push $1
  IfSilent sp_firewall_gone
  nsExec::ExecToStack 'netsh advfirewall firewall show rule name="${SP_FIREWALL_RULE}"'
  Pop $0
  Pop $1
  StrCmp $0 "0" 0 sp_firewall_gone
  ExecShell "runas" "netsh.exe" 'advfirewall firewall delete rule name="${SP_FIREWALL_RULE}"' SW_HIDE
  sp_firewall_gone:
  Pop $1
  Pop $0
!macroend
