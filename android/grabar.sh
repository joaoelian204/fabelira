#!/bin/bash
# grabar.sh salida.mp4     graba en el teléfono virtual el video de la app que sale en la página web.
# Antes: ./gradlew assembleDebug assembleDebugAndroidTest, instalar los dos APK y tener abierto el emulador.
set -euo pipefail
en=(adb -s "${ANDROID_SERIAL:-emulator-5554}")
[[ ${en[2]} == emulator-* ]] || { echo "Solo en el teléfono virtual: borra los datos de la app" >&2; exit 1; }
demo() { "${en[@]}" shell am broadcast -a com.android.systemui.demo -e command "$@" >/dev/null; }
"${en[@]}" shell settings put global sysui_demo_allowed 1
"${en[@]}" shell settings put system show_touches 1
"${en[@]}" shell settings put secure show_ime_with_hard_keyboard 0 # sin el teclado encima
demo enter; demo clock -e hhmm "$("${en[@]}" shell date +%H%M)"; demo battery -e level 100 -e plugged false; demo notifications -e visible false
demo network -e wifi show -e level 4 -e fully true -e mobile hide
"${en[@]}" shell dumpsys deviceidle whitelist +app.fabelira.prueba >/dev/null # sin el aviso de la batería
limpia() { "${en[@]}" shell dumpsys deviceidle whitelist -app.fabelira.prueba >/dev/null; "${en[@]}" shell settings put system show_touches 0; demo exit; }
trap limpia EXIT
"${en[@]}" logcat -c
"${en[@]}" shell screenrecord --bit-rate 16000000 --time-limit 60 /sdcard/fabelira.mp4 &
"${en[@]}" shell am instrument -w -e video si -e class app.fabelira.VideoTest app.fabelira.prueba.test/androidx.test.runner.AndroidJUnitRunner
"${en[@]}" shell pkill -INT screenrecord || true
wait || true
"${en[@]}" pull /sdcard/fabelira.mp4 "$1"
"${en[@]}" logcat -d -s Video:I
