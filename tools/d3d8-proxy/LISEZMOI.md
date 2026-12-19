# Mandataire Direct3D 8 (diagnostic)

`d3d8proxy.c` : un `d3d8.dll` qui charge `wined8.dll`, journalise dans `d3dproxy.log` (dossier courant de la démo) les appels
d'énumération de `IDirect3D8`, `CreateDevice`, et, en corrigeant en place les tables virtuelles du périphérique, `CreateTexture`,
`CreateRenderTarget`, `CreateDepthStencilSurface`, `CreateImageSurface`, `GetSurfaceLevel`, `LockRect`/`UnlockRect` (avec les rectangles et
les codes de retour), `CopyRects`, `UpdateTexture`, `SetRenderTarget`. Il écrit aussi l'image mémoire de l'exécutable (`exe.dump`) et de
quelques DLL au premier `Direct3DCreate8` (exécutables compressés : chercher les chaînes et les références dans l'image décompressée).

    i686-w64-mingw32-gcc -O2 -shared -nostartfiles -mstackrealign -o d3d8.dll d3d8proxy.c -lkernel32 -luser32 \
        -Wl,--kill-at -Wl,-e,_DllMain@12
    python3 -I tools/tryitem.py ÉLÉMENT --dll-pack DOSSIER_DU_d3d8.dll

`--kill-at` est indispensable (sans lui l'export s'appelle `Direct3DCreate8@4` et DPMILD32 répond « cannot resolve imports »).
Les noms de modules à copier (`dumpmod`) sont à adapter à la démo. Trouvé ainsi : Miracle (LockRect avec un rectangle plus grand que
la surface).
