# Open a shell as administrator (Windows)

**Open as administrator** starts a local PowerShell or Command Prompt with administrator rights in a separate
MyXterm window. The rest of MyXterm keeps running with your normal rights.

## How to open one

- Right-click a local tab (PowerShell, Windows PowerShell or cmd) and choose **Open as administrator**. The new window
  runs the same kind of shell.
- Or right-click the tab strip, or open the arrow beside **+**, and choose **New terminal as administrator**. This
  opens your default local shell.

Windows then asks for consent (the User Account Control prompt). Choose **Yes** and the window opens. If you choose
**No**, MyXterm shows a short note that no administrator shell was opened. Nothing is retried.

MyXterm only asks after one of these two menu clicks. Restoring tabs, presets, workspaces, Run on N, pasted
addresses and command-line arguments never open an administrator shell.

## "Unknown publisher" in the consent prompt

MyXterm's programs are not code-signed yet, so Windows shows **Unknown publisher** and a yellow banner. The program
named in the prompt is **MyXterm administrator shell** (`myxterm-admin-shell.exe`) in
`C:\Program Files\MyXterm`. If the prompt names any other program or folder, choose **No**.

## Which shells

PowerShell 7 (if installed in `C:\Program Files\PowerShell`), Windows PowerShell and Command Prompt. MyXterm finds them
in the Windows folders itself; it never uses `PATH` or a path from a saved session. Other shells (Git Bash, WSL, a
custom program) open Windows PowerShell instead.

The shell starts in `C:\Windows\System32`, as Windows' own administrator consoles do.

## Your profile scripts are not run

The administrator shell starts **without your profile code**:

- PowerShell starts with `-NoProfile`, so `$PROFILE` scripts are not run.
- Command Prompt starts with `/D`, so the AutoRun commands in the registry are not run.

Any program running as you can change those files and registry values. Running them in the administrator shell would
give that program administrator rights. To load your profile anyway, run it yourself in the window:

```powershell
. $PROFILE
```

## How to recognise the window

- The title starts with **Administrator:** and says **ADMIN**, the shell, and the account it runs as.
- A strip at the top shows an **ADMIN** plate and the account (`as DOMAIN\name`). The account can differ from yours when
  someone else's administrator account was entered in the consent prompt.
- A dashed frame runs around the whole window.

## Pasting

Pasting text that contains a line break, or a hidden character, shows the text first. Press **Enter** to paste it or
**Esc** to cancel. Copy with Ctrl+Shift+C or Ctrl+Insert, paste with Ctrl+Shift+V or Shift+Insert. A right click
copies the selection; it never pastes.

## Which copies of MyXterm offer it

Only MyXterm installed with the **MSI installer** (in `C:\Program Files\MyXterm`). Before every launch, and again in the
administrator window itself, MyXterm checks that only administrators can change that folder. If they can't, a file
someone placed there could run with administrator rights.

- **Portable and zip copies, and Scoop installs**: the menu item is greyed and says why. These folders can be changed
  without administrator rights.
- **Microsoft Store version**: not available yet.
- **macOS and Linux**: there is no such menu item. Use `sudo` in a terminal.

## Why a separate window and not a tab

If an administrator shell ran inside MyXterm's normal window, any program running as you could type into it by sending
keystrokes to that window. Windows does not block this between programs of the same user. A separate administrator
window is protected by Windows: programs without administrator rights can't send it input. Windows Terminal works the
same way.

## Known limitations (0.1.4)

- The administrator window is in English only. Translating it would mean reading your MyXterm settings from your
  profile, which this window never does.
- The window uses MyXterm's bundled font. For characters that font doesn't have, Windows may use a font installed
  only for your account.
- PowerShell can still load a module from your own module folder when you type a command that the module provides.
- The window follows light, dark and Windows high-contrast mode. High contrast is read when the window opens. Switch
  it before opening the window.
- Not yet checked by hand on Windows 10 or 11; covered by automated tests only.
