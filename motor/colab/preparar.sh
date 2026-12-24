#!/bin/bash
# Se ejecuta en la maquina de Colab: instala lo que le falta para el motor de voces (versiones fijas) y baja los modelos, todo a la vez.
cd /content/fabelira; rm -f modelos.ok director.ok preparado.mal
trap 'touch preparado.mal' ERR; set -eE
(
  # aprovecha el torch que Colab ya trae: son 340 MB en vez de 6 GB
  uv venv -q --allow-existing --system-site-packages --python /usr/bin/python3 /content/vl
  for i in 1 2 3; do
    uv pip install -q --python /content/vl/bin/python --no-deps qwen-tts==0.1.1 transformers==4.57.3 \
      huggingface-hub==0.36.2 tokenizers==0.22.2 accelerate==1.12.0 sox==1.5.0 einops==0.8.2 onnxruntime==1.32.0 \
      faster-whisper==1.2.1 ctranslate2==4.9.4 av==19.1.0 num2words==0.5.14 docopt==0.6.2 nvidia-cublas-cu12==12.9.3.13 && break
    [ $i = 3 ] && exit 1; sleep 3
  done
  # shellcheck disable=SC2155  # si falta una carpeta se sigue igual
  export LD_LIBRARY_PATH="$(ls -d /content/vl/lib/python3*/site-packages/nvidia/cublas/lib):$(dirname "$(find /usr/local/lib /usr/lib -name libcudnn.so.9 2>/dev/null | head -1)"):/usr/lib64-nvidia:$LD_LIBRARY_PATH" TF_CPP_MIN_LOG_LEVEL=3 USE_TF=0
  setsid nohup /content/vl/bin/python -u trabajador.py > trabajador.log 2>&1 < /dev/null &
) & a=$!
(
  python3 bajar.py modelos base=Qwen/Qwen3-TTS-12Hz-1.7B-Base@fd4b254389122332181a7c3db7f27e918eec64e3 oido=dropbox-dash/faster-whisper-large-v3-turbo@0a363e9161cbc7ed1431c9597a8ceaf0c4f78fcf
  touch modelos.ok
  # el que lee el guion para poner la emocion: si no llega, las voces salen igual
  python3 bajar.py modelos director=Qwen/Qwen3-1.7B@70d244cc86ccca08cf5af4e1e306ecf908b1ad5e && touch director.ok || true
) & b=$!
wait $a; wait $b
