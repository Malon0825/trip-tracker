# usage: tools/emu-start.sh A|B  (our own emulators only)
cd "$(dirname "$0")/.."; source tools/env.sh; [ "$1" = B ] && { P=5562; M=2560; } || { P=5560; M=3584; }
exec "$EMU" -avd OurDays_$1 -port $P -memory $M -cores 4 -no-window -no-audio -no-boot-anim -no-snapshot -gpu host > test-out/emu$1.log 2>&1
