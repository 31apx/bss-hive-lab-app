#!/bin/bash
# icon.png (1024 px) -> icon.icns for the Mac and icon.ico for Windows
set -e; cd "$(dirname "$0")"; T=$(mktemp -d); mkdir "$T/i.iconset"
for s in 16 32 128 256 512; do sips -z $s $s icon.png --out "$T/i.iconset/icon_${s}x$s.png" >/dev/null; sips -z $((s*2)) $((s*2)) icon.png --out "$T/i.iconset/icon_${s}x$s@2x.png" >/dev/null; done
iconutil -c icns "$T/i.iconset" -o icon.icns
python3 - "$T/i.iconset" <<'P'
import struct,sys
d=sys.argv[1]; im=[(16,'16x16'),(32,'32x32'),(64,'32x32@2x'),(256,'256x256')]; b=[open(f'{d}/icon_{n}.png','rb').read() for _,n in im]; o=6+16*len(im); h=struct.pack('<HHH',0,1,len(im))
for (s,_),x in zip(im,b): h+=struct.pack('<BBBBHHII',s%256,s%256,0,0,1,32,len(x),o); o+=len(x)
open('icon.ico','wb').write(h+b''.join(b))
P
rm -rf "$T"
