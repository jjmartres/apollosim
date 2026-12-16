# The README's demo (APS-93): a saved flight resumed 20 s into P64, landed by the computer at
# ten times real time, then the debrief against Apollo 11. Run it with scripts/demo.sh, which
# builds apollosim and prepares the saved flight in a scratch settings folder.

Output assets/demo.gif

Set Shell "bash"
Set FontFamily "JetBrainsMono Nerd Font Mono"
Set FontSize 14
Set Width 1480
Set Height 1010
Set Padding 12
Set Theme "Catppuccin Mocha"
Set Framerate 12
Set TypingSpeed 0ms

Hide
Type "clear && apollosim"
Enter
Sleep 1.5s
Show

# The mission select screen lists the saved flight: resume it.
Sleep 2.5s
Type "l"
Sleep 2s
# Time warp ×10: the computer flies the approach and lands.
Type "+"
Sleep 300ms
Type "+"
Sleep 300ms
Type "+"
Sleep 24s
# Ten seconds after touchdown (one at ×10) the debrief opens.
Sleep 7s
Type "q"
Sleep 500ms
