# sourced by the other scripts. Set these three first:
#   APP=<public ip of the app machine>  APP_PRIVATE=<its private ip>  LOAD=<public ip of the k6 machine>
: "${APP:?}" "${APP_PRIVATE:?}" "${LOAD:?}"
app(){ ssh -o LogLevel=ERROR root@"$APP" "$@"; }; load(){ ssh -o LogLevel=ERROR root@"$LOAD" "$@"; }
# starts one server on core 1 of the app machine, port 8080
start(){ app "pkill -x blood-json; pkill -x rust-hyper; sleep 0.5; cd /root/lab; B=\$(ls */out/$1 */target/release/$1 2>/dev/null | head -1); WORKERS=1 PUBLIC=1 PORT=8080 setsid nohup taskset -c 1 \$B >/root/$1.log 2>&1 </dev/null & sleep 1; pgrep -x $1 >/dev/null && echo started $1"; }
