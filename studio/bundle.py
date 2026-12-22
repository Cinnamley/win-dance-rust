from pathlib import Path
from base64 import b64encode
root=Path(__file__).resolve().parent
wasm=(root/'target/wasm32-unknown-unknown/release/dance_preview.wasm').read_bytes()
out=root.parent/'bin'
out.mkdir(exist_ok=True)
(out/'DanceStudio.html').write_text((root/'index.html').read_text(encoding='utf8').replace('__JLIB__',(root/'techniques.js').read_text(encoding='utf8')).replace('__JMODE__',(root/'cues.js').read_text(encoding='utf8')).replace('__WASM__',b64encode(wasm).decode()),encoding='utf8')
