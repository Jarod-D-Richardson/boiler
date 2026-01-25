target extended-remote :3333
monitor arm semihosting enable
set print asm-demangle on
set print pretty on
load
# break main
# continue
