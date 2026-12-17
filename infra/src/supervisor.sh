set -eu
umask 077
work=/tmp/installapps-"$1"
mkdir "$work"
cd "$work"
trap 'rm -f script cancel; rmdir "$work"' EXIT
cat > script
exec 3< script
rm script
setsid bash --noprofile --norc /proc/self/fd/3 </dev/null &
pid=$!
while kill -0 "$pid" 2>/dev/null; do
    if [[ -e cancel || $SECONDS -ge $2 ]]; then
        kill -TERM -- "-$pid" 2>/dev/null || true
        for ((i=0;i<30;i++)); do
            kill -0 -- "-$pid" 2>/dev/null || break
            sleep 0.1
        done
        kill -KILL -- "-$pid" 2>/dev/null || true
        wait "$pid" || true
        exit 124
    fi
    sleep 0.05
done
wait "$pid"
