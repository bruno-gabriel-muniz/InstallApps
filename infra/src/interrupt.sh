set -eu
work=/tmp/installapps-"$1"
for ((i=0;i<10;i++)); do
    [[ -d $work ]] && break
    sleep 0.05
done
[[ -O $work ]] || exit 1
touch "$work/cancel"
for ((i=0;i<75;i++)); do
    [[ -d $work ]] || exit 0
    sleep 0.05
done
exit 1
