// SPDX-License-Identifier: GPL-3.0-or-later
//! Logiciels tiers que Bare86 va chercher lui-même, à leur source officielle,
//! et range dans son répertoire de données (`~/.local/share/bare86`, ou
//! `$XDG_DATA_HOME/bare86`) : HX DOS Extender (Japheth, freeware, « may be
//! used for any purpose », librement redistribuable), pour les programmes
//! Win32. Téléchargé par `curl` au premier programme Windows lancé sans HX,
//! version fixée et empreintes SHA-256 vérifiées. Et DOS/32A (Narech K.,
//! licence de type BSD), présenté sous le nom `DOS4GW.EXE` aux programmes
//! liés à l'amorce de DOS/4GW qui ne fournissent pas l'extendeur (démos :
//! Fukwit Daddy, 303) ; son site d'origine a disparu, il vient du dépôt
//! figé de FreeDOS 1.3 (ibiblio). Sa licence demande, en cas de
//! redistribution, la mention « This product uses DOS/32 Advanced DOS
//! Extender technology. » : Bare86 ne le redistribue pas, mais la porte
//! (README).

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Version de HX et archives de sa page de publication (GitHub de Japheth).
const HX_VERSION: &str = "2.23";
const HX_RELEASE: &str = "https://github.com/Baron-von-Riedesel/HX/releases/download/v2.23";
const HX_ARCHIVES: [(&str, &str); 2] = [
    ("HXRT223.zip", "20510cf66d6c8704f66f908f8fbf9783198195c1e043a6ca9fb6adeadf8785c9"),
    ("HXGUI223.zip", "d9f1962369d609c492ed534d886e697fc6bb0f3f94152674d64ab5f06e663b50"),
];

/// Bibliothèques d'exécution de Visual C++ 6.0 (MSVCRT, MSVCP60, MFC42…), que les programmes Windows des années
/// 1998-2001 supposent présentes et que HX ne fournit pas. Microsoft les distribuait à part (`vc6redistsetup_enu.exe`,
/// SP4, novembre 2000, KB Q259403) ; l'adresse d'origine est morte, Bare86 prend la copie de la Wayback Machine
/// (fichier identique, octet pour octet, à ce que Microsoft publiait : empreinte vérifiée).
const MSRT_URL: &str = "https://web.archive.org/web/20120707155520id_/http://download.microsoft.com/download/vc60pro/update/1/w9xnt4/en-us/vc6redistsetup_enu.exe";
const MSRT_SHA256: &str = "cf9d0dd968e78d5e685a6ea6ab58ec438ac0ac24316b14d271b02cf3cced67d9";
/// DLL retenues du paquet (HX a déjà ses OLEAUT32, etc.).
const MSRT_FILES: [&str; 6] = ["msvcrt.dll", "msvcirt.dll", "msvcp60.dll", "mfc42.dll", "mfc42u.dll", "olepro32.dll"];

/// Direct3D « retained mode » (`d3drm.dll`) et son lecteur de fichiers `.x` (`d3dxof.dll`) : DLL de Microsoft que
/// wine9x n'a pas (celles de Wine ne dessinent presque rien) ; elles tournent au-dessus de la DirectDraw de wine9x.
/// Paquet DirectX 7.0a pour Windows 9x (`DX7Aeng.exe`, décembre 1999), copie de la Wayback Machine de
/// `download.microsoft.com` ; les deux DLL sont identiques, octet pour octet, à celles du DirectX 7a français d'un
/// CD-ROM de magazine de l'époque.
const DX7_URL: &str =
    "https://web.archive.org/web/20040611183440id_/http://download.microsoft.com:80/download/win98SE/Update/7.0a/W9X/EN-US/DX7Aeng.exe";
const DX7_SHA256: &str = "564de93dcc50691480332e2ccb5565908760b295faa70f8c68854f69dad87189";
const DX7_FILES: [&str; 2] = ["d3drm.dll", "d3dxof.dll"];

/// wine9x (https://github.com/JHRobotics/wine9x, LGPL) : WineD3D de Wine 1.7.55 porté sur Windows 9x, qui donne
/// DirectDraw et Direct3D 1 à 7 (`winedd.dll`), Direct3D 8 (`wined8.dll`) et 9 (`wined9.dll`) au-dessus d'OpenGL
/// (`wined3d.dll`), donc de l'`opengl32.dll` de Bare86. HX n'a ni Direct3D ni `d3d8.dll`/`d3d9.dll`.
/// Binaires du fork de Bare86 (https://github.com/nicolasbauw/wine9x : `Lock` accepte toute taille de
/// `DDSURFACEDESC`, comme Windows ; éclairage GLSL des lumières D3D ≤ 6 de portée nulle), compilés sans journaux ; `LockRect` de Direct3D 8 rogne un rectangle qui dépasse la surface (Miracle, bare86.3).
const WINE9X_URL: &str = "https://github.com/nicolasbauw/wine9x/releases/download/v1.7.55.45-bare86.7/wine9x-1.7.55.45-bare86.7.zip";
const WINE9X_SHA256: &str = "e22c6dc85a23865c1b54113d8a00020ae25770e7422ff0d01afa6553db391852";
/// `WINED3D.DLL` de cette version : une autre (version officielle installée avant) est remplacée.
const WINE9X_WINED3D_SHA256: &str = "fedd1022dab6dac8ff2e8bca1f4e205f81cffa3a2b311d250b6e2c68b981e154";
/// `WINED8.DLL` de cette version (bare86.3 : `LockRect` rogne un rectangle qui dépasse la surface ; bare86.4 : `CheckDeviceFormat` refuse L8) : l'installation est à jour si les deux concordent.
const WINE9X_WINED8_SHA256: &str = "6360bbde4829186516732ce811c43221553c7fbfaddf7fdf42034c0ab293e9db";
/// `WINEDD.DLL` de cette version (bare86.6 : plusieurs périphériques Direct3D sur un même objet DirectDraw) : elle fait partie du contrôle, car une release peut ne changer que celle-là.
const WINE9X_WINEDD_SHA256: &str = "67e5307b720c53287aa01b097909fd32ceb3dceea63cd1c639c4af959ccb3544";
/// Fichier de l'archive -> nom sous `hx/BIN`. Le chargeur de HX renomme `ddraw.dll` en `dddraw.dll` avant de le
/// chercher : la DirectDraw de wine9x (`WINEDD.DLL`) est servie sous le nom `DDDRAW.DLL` aux programmes Direct3D
/// seulement (`dos::win32::wants_wine_ddraw`), les autres gardent celle de HX.
const WINE9X_FILES: [(&str, &str); 6] = [
    ("wined3d.dll", "WINED3D.DLL"),
    ("winedd.dll", "WINEDD.DLL"),
    ("wined8.dll", "WINED8.DLL"),
    ("wined9.dll", "WINED9.DLL"),
    ("wined8.dll", "D3D8.DLL"),
    ("wined9.dll", "D3D9.DLL"),
];

/// DOS/32A 9.1.2 : paquet du dépôt de FreeDOS 1.3 et son empreinte.
const DOS32A_URL: &str = "https://www.ibiblio.org/pub/micro/pc-stuff/freedos/files/repositories/1.3/util/dos32a.zip";
const DOS32A_SHA256: &str = "f9094975c61d03a5c3fffc778f49f46995d4a9ade0ec0c9b2e9750f987198f86";

/// DOS/4GW 1.97 tel que le distribue Open Watcom (`bld/redist`), à une révision figée. Ses droits de
/// redistribution ne sont pas clairs : il n'est jamais livré avec Bare86, seulement téléchargé chez l'utilisateur,
/// à sa demande (`--install-runtime`).
const DOS4GW_URL: &str = "https://raw.githubusercontent.com/open-watcom/open-watcom-v2/1b9e0ce0d53e289b194120e3e1cba76c6cab867e/bld/redist/dos4gw/dos4gw.exe";
const DOS4GW_SHA256: &str = "b8265123ac8a189637448618409ef3ecd2e9f3e1a47062c685a02240f688dec1";

/// `--dos32a` : DOS/32A même si DOS/4GW est installé.
static PREFER_DOS32A: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_prefer_dos32a(on: bool) {
    PREFER_DOS32A.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Répertoire de données de Bare86.
pub fn data_dir() -> Option<PathBuf> {
    match std::env::var_os("XDG_DATA_HOME").filter(|d| !d.is_empty()) {
        Some(d) => Some(PathBuf::from(d).join("bare86")),
        None => std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/bare86")),
    }
}

/// Répertoire de HX s'il est installé (son chargeur présent).
pub fn hx_dir() -> Option<PathBuf> {
    let dir = data_dir()?.join("HX");
    dir.join("BIN").join("DPMILD32.EXE").is_file().then_some(dir)
}

/// Binaires du fork de HX de Bare86 (https://github.com/nicolasbauw/HX), qui remplacent ceux de HX 2.23 :
/// nom sous `BIN`, adresse, SHA-256 du binaire du fork, SHA-256 des binaires officiels qu'il remplace.
/// `DPMILD32.EXE` garde l'en-tête de l'exécutable tel qu'il est dans le fichier (les programmes empaquetés avec
/// Petite 2.3 le vérifient) ; `DGDI32.DLL` : `SetDIBits` copie `cScanLines` lignes, `RASTERCAPS` déclare
/// `StretchBlt` et `StretchDIBits`, `BitBlt` convertit entre pixels 5-6-5 et 5-5-5 (.28), `GetDeviceCaps` donne HORZSIZE/VERTSIZE/ASPECT* (.29) ; `DUSER32.DLL` : `UpdateWindow` sans WM_PAINT pour une fenêtre invisible (.31) ; `DDDRAW.DLL` : surfaces sans `DDSD_CAPS` et `DDSD_LPSURFACE` (.31). `DSOUND.DLL` : ordinaux DirectX 8 ; `DINPUT8.DLL` nouvelle (.32) ; `DINPUT.DLL` : axes relatifs de la souris (.37) ; `DUSER32.DLL` : `SendMessageA` ignore un handle qui n'est pas une fenêtre, `SetWindowContextHelpId` pour MFC42 6.0 (.38), `SetTimer` rend l'identifiant, texte d'une liste déroulante = élément choisi (.39), `GWL_ID`, file de messages (WM_PAINT retiré sans perdre le suivant, filtre par fenêtre parente) (.40), clic souris sur un bouton standard (BN_CLICKED), fenêtres agrandies redimensionnées au changement de mode (.41), `EndDialog` d'un dialogue non modal le cache, activation après un dialogue (.42) ; `DKRNL32.DLL` : `RtlUnwind` lève le verrou des fils posé par le répartiteur d'exceptions (.43) ; `DPMILD32.EXE` : pile d'au moins 64 Ko, `DUSER32.DLL` : `SendMessageA`/`IsWindow` sur un handle illisible (.44) ; `DKRNL32.DLL` : 4 octets de marge par bloc du tas, alignés sur 8 (.45) ; `DSOUND.DLL` : un tampon primaire lancé ne retient plus le secondaire, `SB16.DLL` : tampon DMA libéré réalloué (.50) ; `WINMM.DLL` : un bloc en boucle qui finit en cours de remplissage repart au début, `SB16.DLL` : tampon DMA de 8 Ko au lieu de 16 Ko (FMOD 3, Vpitrod) (.51) ; `OLE32.DLL` : `CreateStreamOnHGlobal`, repli sur `QUARTZ.DLL` ; `OLEAUT32.DLL` : `OleLoadPicture` ; `DKRNL32.DLL` : `HeapFree` d'un bloc invalide ; `DUSER32.DLL` : modes à 60/75/85/100 Hz, listes de 256 éléments ; `QUARTZ.DLL` nouvelle (.52). On ne remplace un fichier que s'il est le binaire officiel (celui de
/// `DGDI32.DLL` a deux empreintes : brut, ou corrigé par `HX_PATCHES`) ; un fichier absent (que HX n'a pas :
/// `MSVFW32.DLL`, `AVIFIL32.DLL`…) est installé ; un échec n'est pas fatal.
const HX_FORK_RELEASE: &str = "https://github.com/nicolasbauw/HX/releases/download/v2.24-bare86.66";
const HX_FORK_FILES: [(&str, &str, &[&str]); 23] = [
    // SHELL32.DLL : ExtractIconA (HX 2.23 n'avait qu'un bouchon renvoyant 0) ; le SHELL32 officiel est remplacé
    (
        "SHELL32.DLL",
        "4fa82045bc61dabb478d8a12a77a2a11a1f7644180516afe2a49e6086d992eaf",
        &["dadde15246477853d872a78e0be2de865ddb3917f85a474f7e34ea48820aef87"],
    ),
    (
        "DPMILD32.EXE",
        "2067aa1caace680e45f5e0e5511b644c84f7210eac82f11d39f8a8db15301f8e",
        &["1776aedfa71acf0c08d82e1dc3482e6b2a4a828fc32cf53409cb6115d9f5f26a", "85952d27f8383f002a28e287d9f30160b2baa4b94c7926bd92bf4391392ee566", "bb3dee8067dbeeaf4986adae82dd77cf04c8280dc1c45cf2ac9f5b8b6dfc078c", 
            "5db83c24b9a39b0213eb440c2f6f091ade109c015fa70e4e1a07752f18fba643",
            "3a460e8158bbde0e147a9ac1ae110c0603a8883aeed598a9279dc1efaf6fa8d4",
            "02a94dbbc79b05bd06f54845cb6d1b143337ecc7265a7c17bc1539c61c978ec3",
        ],
    ),
    (
        "DGDI32.DLL",
        "071b4c54979450b22e5c944dce872a6a9949562258257eefb21831813477f3dd",
        &["ed499113d17922f83bb066d64a8028d216f87191bcfda9799c0f35597ebf3368", "73f9b9ec031e31c5e3b8e60966610e607020e54f2df1350c96dc7c51c4883414", "792b24a42a2ba0eefe782d55204daef5cf50981942f22d248cc51c33feedeed5", "b411e0efd4920835c6e9f35ea96e2714e758c26fd26d9775786512311086049f", "095b0f50915dc1c81de4c6cb047a3a6f89c4924d1ded30b9c7e43d10a70d5a0b", "0d8ff604a6836b04581bdeb17d8b7c309407f63a0c8902a13a921f360454643e", "e869a9f313d87e164fd7b521e0191b3de5b52e6288fcb06d71b8902f2fd6f565", 
            "55c3c281b2ee63c58a5d90be3db933042465c77d904c53719c34f08b44d21030",
            "6fdc191980eab589cabf849d91aad9e6ec8178235abfa21d40aa2f52b7739e77",
            "834bbbb9ff2e01c5c04cd00b72fc7306b6b65730511524c2879bc87d67af4913",
            "08a1c62160d177420ba9c74d3c2f20954d12d105e3e7509c4a8a4af8cdd8a2d3",
            "a5b4e8691d3aadaa34ba6956463fd8a57436fde786f4e4956a54a4ee4064d758",
            "1cdcc7785db46c93143912a6d47bb13a2efe94e1ddd5ca59ef7e13df459c7d62",
            "f6312813bac8bf3402f179b7965ad01b8d2b81f629b8a290fcb127a5deacb4d6",
            "fd10cb7497ad3605d573a5a9d0537e66fde205a7cfb743d370368f4768ee5d4b",
            "39ef30e57b498ea829eb10670d3164b11ecf805fc886e1a32fa3730733ec2a58",
            "d41ae9fcb7de5d693da0bf6b91649b889801ef3416e78ca12c2994c0c6e8c8c3",
            "19674b98e36ed5b87eac7fbed400179266a0687764ed4cd59631795706025af3",
            "1e17bac09e2f38655d7a90310cae5bf7a30483bde592cc97d23dc02d51bba924",
            "e298f7f5da1e678317b25a144b610739cc42fc285e05c17f28a29071f28bd6e0",
            "860841f1442cbf700049cb2177850a8e641b3e4aadca6223b4a3a9476688929c",
            "598ac51c1102ec9b542c7e1168d9f902c670aefd9bee959f918cdb854000722c",
            "a155cb3d8c074dd5fb17a70d5d30806b01347aec80800b579d374edbd0f80f5c",
        ],
    ),
    (
        "VESA32.DLL",
        "710540d6cd4b6566e6f3fbd5737c3c380ba9473e61fac2e829a70c8e531b29ce",
        &["78f3613fd291ca1446d8482103a5d61a01dab4803b1186b6ef57329b74010531"],
    ),
    (
        "DUSER32.DLL",
        "421e3a579b3198dc45195cb73517da375454fb2356459131e667b9f221510e15",
        &["cd0377faa75c0284840b66259f5007f97ecd2e88391d5a46a005567bae053ba0", "ef9b11ad1d3abb86f0eb944b37b2e021431927d7acce8a3b97d1dbcb4e1bbebe", "9dd1f5f4835a9404c7fbe56c44f49e5cb1b37c20db4c4ba07e0ef23ab0b49295", "70507fc8d395a35c00b6208b4d09b1354c2c596c86fb3ffceb67de7459627bf2", "c36faa37fc142d16f0ba94cde134a8a74d3e948906283765e70e30d9b94f9bf5", 
            "3f3f0f8418bc1d7de4dcd6166769c5e89fec0efb9b4c75f8deadbf9711c32732",
            "5ed7193db857da1def6a157143bb0ced7b440ca87ddab889a83dc58b1cfe5018",
            "f91672c5780af04ace7f5c51f9ae06542e61daba3a3a6e3f73ce0d6aa5f098bc",
            "e9352a83bf0bb9444721282e15c95fb969dc20b7eefac4c8b6ff528670a19695",
            "0a1ae8c1b853377ebb02c825c3ae513f14c2cc11a23426ae18f761c9a4bc0b33",
            "b250d0163e9bbe0115ae5bafce00c997827192f78153272ec8bc9a0629f48533",
            "1a8bd87e59aa1801d9e161106ee8c21a8686b127bbfda6f3431c25355c342b17",
            "1e65115be1974ab8704e90b38fbe85fc65ce0a04e68fdda6ff050e0fe8db852f",
            "ccef4b496b98f4205e82e7846bfee5913c830695ab934f1371d4c23880fae0e0",
            "ab82a8660e26f9c6160307c7cf6e484ce5528539dc330a2ecd059f1a6a6545e3",
            "270b6dbdfce754db0117345883e6af00ffa2523d6d3b1de62e82050d1b0e3df8",
            "bf9bb4891b28b90c52be3bcd17147499282c4a20cb1a1008755ac8fd26f5daae",
            "336fef50fe826d73ac26e7bd872b23736d8d6cde8117bc463ba5e7a6ab06e411",
            "9c95d23a3b3f06bb682416b89693b16e87931788076660fb48c50fee826f4f92",
            "74f4bd51669a1949caa992778a2d618ac1424407752348d71d8f20d925f31dd3",
            "c8a6cad73f0ca9d12f4f2ea2909741f909ea7d2774ac73bc9f9cbeca874917d9",
            "b65cae531c9252589442ad07c6e871cc8e4aac146414232e07964d88a13617e4",
            "4e9b790223526a37f3f3ed539f8c11faad89e114f612325b61b33886516938e7",
            "247c9b03ecc058ac8f5e9bf800a88e7f735e5c3b657735f1ca8c62e7a014f7ae",
            "9f8dd1357ae981d27ea564536977911cf8b830acbf915991ae68ef880f272082",
            "3cc6c4d516aa7723aa1aaa970d37356a53643c337271b3afb66c7e6848ec7cac",
            "5e28a471df2a623c399e5d61a02dc2181e4ec233b0d3fb3f70bd15c0711d1e0a",
            "7f09774905555f067936d68577249dac71e1cbd1efe6864a58453f772d7659f8",
            "d7f6eda251ab073a92f0d41c2b22482609ee4b3127a44c3e20160e99a75477cc",
            "d3f162e18968922b4f639e56dd4dcf4661e62861feb8b678647d20ab27292928",
        ],
    ),
    (
        "WINMM.DLL",
        "f6fff2c8e5e93ab68eb71bd6c4ad196325b33c4a57f354b4780d682b6e6cd9c2",
        &["a3c745d5c27a7ea621a3fdfae6731af46e58e07f6202a7c37e08450d2025115c", 
            "9d56c7d5501d6e3a85b78f028b6272d03fb950e4ffd40cb85499d7f9f2dce800",
            "feef20a07d4cff7201dc828a1e039e767756cb36a6cd6e16004785f316595b74",
            "569ecc69f6300dd646a14e28a920eb504e7a14ca0f8076693640ea913a9c6048",
            "c1757d8dc2a4005ed47e6c00d70db83eb46298f10c001e25a927c071dad37bdf",
            "99642f54f06d74281ffe91aedb99d752a543af80df415b598767038747190d25",
        ],
    ),
    // OLE32 et COMCTL32 reconstruits (IsEqualGUID, CoBuildVersion ; InitCommonControlsEx)
    (
        "OLE32.DLL",
        "13a4f18ced360809cbb9fdcacaa3c76ce16427da5b048ece7107e8b5e141d568",
        &[
            "6ad368dd773087a3e936668176d73afa4fca880f5a2402edf555c9b55e674b18",
            "26583ff37329eb4c792476df1acf87f66f5002ff5f7bf17edde9aba2ff14b4d8",
            "92d3cc2ef79cc8ab295866efd48f856628450f52b83302650de71abc23b1128a",
            "7e2ac1b7ee298daac33c3e987e8507263ea95efed7e885847bf1d3188c6adece",
        ],
    ),
    (
        "COMCTL32.DLL",
        "6607995a2541c5fde394be442622b55fa84c6822c8f1c3031be1a8ef0bc2fb8c",
        &[
            "3738907a38cd068780930452b10e86f759d559fcceff5dde519d253b1010f9f0",
            "969968782b79bab7c7c98074a815f5a5bfece24546466c47895da320e2108605",
            "940e46fd80ffe6eb1c9a390933f882bdbb898978712881d9b57f5044d0453734",
        ],
    ),
    // VERSION : VerQueryValueA/W (bouchons dans HX 2.23) ; exigée par la DllMain de ijl11.dll (JPEG d'Intel)
    (
        "VERSION.DLL",
        "476618ddf75f84eafe59eb3a33525fc0709c7e2d932c8625d315f8f342488dbc",
        &["505ddfb11202c3af401e2b5f5d162737a83e6167843e86a2276c7e37f31af8c7", "50291e9ed91fffd3bdc6867d2a8edefaf30157258490d00d1974587f9e0e96ed"],
    ),
    // DDDRAW : modes 8 bits palettisés, modes 15 bits annoncés en 16 bits 5-5-5 (OpenPTC : « unsupported bits per pixel »)
    (
        "DDDRAW.DLL",
        "69372460e901531416226c671a2a4cd525929444166211e058d41b9ab560127c",
        &["0aaf2543aef4d4695df68bdba05ad91279b466a6ce626c670ddbb8b817c24133", 
            "24b9598c3ec8b2aca10649d88b332c665f06d76ae1854ec9069c4ec1f670cdbd",
            "76e72561ce4a3c51bdf13f2f723550ff4b1da5de4a267be670246ffbb0310ca5",
            "f42cd62883939d453b41bee69ab3a54f4571a4ac192ebac7143b8a35decbf2aa",
            "a53dd3771d325f0ad6ab3cafc05d495e47e68c87993e920fe1693cab55ee5461",
        ],
    ),
    // DKRNL32 : MulDiv comme Windows (erreur de division dans HX 2.23) ; exception rattrapée sans bloquer les fils (.43) ;
    // GetVersion avec les bits 31 et 30 comme Windows 9x, pas Win32s (.46) ;
    // la préemption des fils laisse 512 octets intacts sous ESP (.66, hjb2001)
    (
        "DKRNL32.DLL",
        "a11bfbcb6de90a3396fa84e3d9847c76e3594b1582a62267626a130faee41795",
        &["76250f2d0d3842d13afd874d539f9f604affeea6e72fe49b6b9dd94981231ccf", "70965aec945e00541ff3dc73b8e4747bbfbed4fb8e70242d34abd5be826a79b8", "9931aee67430418481953ada5bff242ae08f854a889bce414d3524a27d20507e", "2ec8224aa6fa86f688e34cf51d7e77597b36102ce2554d32d28f96ff412d5062", "c07f4adc9c5c9f8894ee2d5c2a35a43eb2d53d471926092dde5682b532349955", "316f164990e1c52568604c04101ade2daf7edaa1c70609a4698f107a6d336800", "d8226d0fa4462accc9eebb9fdb2f6a2cc17080a13f20daca7cd3dbec5dea077b", "a6e6e51830152c88323d94578b00c273c5eb03fac240d15f54627ebd57e9c6e6", "4d687c9dfa590eb29780103efe17c5ccdf7cf6ac815e2a09fad4f5fb9972c338", "31486876b2979f6d9eff590d5464f0d3c6709c3ab7abdfc679158f1c1b164d35", "d8844d1b05fe4a1b57ccca6ef5b4720a4bf310ed037da2a7db22ae2f2239605d", "12b0fa9019fe119068357279f37f2388bdaff3672c062ec0ef65cbcd1da5b577", "c5367b1ab94bc6d46cf0268a1c79209821bcb126a41f28c931bdac7773cd9cf8", "3c15a0da84cab195c2d9f1715cf3489b5e9aa077f7c94adc096bf8c967b76811", "3ed444448961dcde22b90d37193e58ac6fe494b1805ff45e183e8c887895fd07", "cee01c83bdb37f8b95e482328c766c76889b2589508a00322b7d07ed705e44e3", "9dbe3d381c144184176fa1f0d6f61bfd9220988310c2b22d68e074e02e253e1a", "21df5dcdb11bed38024a7a1b421a87a000f02d77caf96371aa015f640e63ac65", "e49cc88f16d44e486693c88950454f012335a271252a2e8c3f97b61809691251", "753d679b332a06218478a940fb5ba67cd947088d13a50290c4ccfe1da443309c"],
    ),
    // SHLWAPI.DLL : fonctions de chemin (le paquet officiel n'a qu'un bouchon de 2 Ko) ; MSACM32.DLL : acmMetrics ; COMDLG32.DLL : ChooseColorA (.61)
    (
        "SHLWAPI.DLL",
        "53409798596a737c8a76997bba7cfdd29c541bf2328eee45350caae965bf9b39",
        &["12f8c4a1e849662c5c1168d72659500fcac6959e6d3c2e9da50892ece037f12a"],
    ),
    (
        "MSACM32.DLL",
        "0900c2ed1fdb3c0f94f30793f713fec9555e94a25836a3f393d2a8618833d5ba",
        &["ebdc4575e38b6681e80b9e01843e804ad94a636c10895b68e468044460d542aa"],
    ),
    (
        "COMDLG32.DLL",
        "6c3332110bbc3803a458c5c0165f2a444bd985aabd95d8805fdb6dcbf5bb65a9",
        &["9938bd3f7ecd0273dc1d075d75dab221845c510eb4afdf8a1d9f79b5912e50ea"],
    ),
    // OLEAUT32 : OleLoadPicture (JPEG, GIF, BMP, PNG par stb_image) ; HX n'exporte que 33 fonctions
    (
        "OLEAUT32.DLL",
        "58962740966b1950322d17e078247348be7c8db2f73522f03703e01ab53dd2be",
        &["aaef564e25fb0f979b3c284083acd6c25a26944500191ca829beff5da46a7541", "4082b64bd3a1560da8b05f856d0bd09e62632d56bdd03d3d29355ef0ca73b778"],
    ),
    // QUARTZ.DLL : graphe de filtres DirectShow pour la musique (MP3, WAV) ; HX n'en a pas, installée si elle manque
    (
        "QUARTZ.DLL",
        "6a0ead76525aba2622045b9f52589cd46bd9500f1bfa79d4fb1c7baddc23b4c8",
        &["810db6def9c60fb279b2d03de9cc68c9d25f80efbec3d6c2846ba29106f7031b"],
    ),
    // WININET.DLL : HX n'en a pas (accès Internet absent : les fonctions répondent « non connecté ») ; installée si elle manque
    (
        "WININET.DLL",
        "9cd285fbd9804584386f9736982175ca46097ec920149454d9882ab27be76bf2",
        &[],
    ),
    // sans équivalent dans HX : installée si elle manque (liste de binaires officiels vide)
    (
        "MSVFW32.DLL",
        "df9f5a6a3df890bc24f5999c15ebbdc13979b31c24d1fdf0e5b054672bbcbeb6",
        &["c97a7a5e0e1691d83e9873eaa41ca1c1168eaf8dc5202b2a1799ec1578253f7c"],
    ),
    // DSOUND.DLL : curseurs bornés à la longueur du tampon, une page de marge après chaque tampon (FMOD lit au-delà) ;
    // ordinaux DirectX 8 (DirectSoundCreate8, énumérations ; fr-008, Kassiopeia, .32)
    (
        "DSOUND.DLL",
        "270663e1739edd7ea121eac5c664873a49518024b959fcd310b3bfaad85473c2",
        &["b829d1545a740615b4050874bc8b302568637506261798c85159acdd5aede2b9", 
            "eddf2f7aca97f790bca65dac07128e8e3cc16b318b28463b7d137bda17d6d08b",
            "800448b3edae61951933b4ea8b013b0bb00ea1de2b4629c604e5550f2aff454c",
            "bb192fa2157621b2da75aa2acaff6076dfeb6767abda9ce86e7fc3e004e64bcc",
            "fe0e44c63ad888d97efd358df9cf941176559120f24aa3d9e87e7a1415841be7",
            "4f70f45d75f3d024eb3b0507c8b2ab1f26c3b9fba8d8e63437ccd0a752b37753",
            "96357181c0f9ab24bf56add6586ad0713efbe24673fea17f9cc11afeae1dca86",
        ],
    ),
    // SB16.DLL : SndFillDMABuffer ne copie pas plus que la place libre du tampon DMA (waveOut ; FUSED, .30)
    (
        "SB16.DLL",
        "1ce83347155f55e21919326ac897a757828858457a3db8459fe4e76e8f9dcc08",
        &[
            "2c2ef6b037a5ac4ee75da98b9c1ee39723cadc5078f60fe9270d500fc22561c0",
            "cd091ddb32b14c56e0e0a88f88bd30101d035ead5c70d91e1770f57e4c1b062c",
            "e0a62ccc21b2260257e217f15e367ec70be6cdfc35d248a5000a07d5362db95a",
        ],
    ),
    // Axes relatifs de la souris : mouvement depuis le dernier GetDeviceState (.37).
    (
        "DINPUT.DLL",
        "1e728fb20d2a2ca531646097e0171fef3f02aad0e3c3e7d28ffb16dfb818cc95",
        &["f8f852644d7efe036b1d8b4eec2cf0cfbcfa814f422a9e917dbd4139697ad000"],
    ),
    // Absente de HX : installée si elle manque (DirectInput8Create au-dessus de DINPUT.DLL, .32).
    ("DINPUT8.DLL", "775b2cb0631c0cb398b4389dd5b5d448db0ac153c4be4130a6b20386929002f5", &[]),
    // Absente de HX : installée si elle manque.
    ("AVIFIL32.DLL", "105b2965fa1cafdae16e8720b231461701b73ad02fc83e90751accdd0ee979b3", &["5466a34896c06f2884d13b5bd348827a2e53a952fd30c52842dcb6a48b6f7233"]),
];

/// Corrections ponctuelles des binaires de HX 2.23 : fichier, décalage,
/// octets d'origine, octets corrigés. Appliquées seulement si les octets
/// d'origine sont trouvés à leur place (idempotent ; sans effet sur une
/// autre version).
const HX_PATCHES: [(&str, usize, &[u8], &[u8]); 9] = [
    // GetDeviceCaps(RASTERCAPS) de DGDI32 (DEVCAPS.ASM) : `mov eax, 0C2B9h`
    // ne déclare ni RC_STRETCHBLT (800h) ni RC_STRETCHDIB (2000h), alors
    // que StretchBlt et StretchDIBits sont implémentés (STRETCH.ASM). Le
    // lanceur de Half-Life exige les deux (« Your graphics card does not
    // support a necessary raster operation ») : 0C2B9h → 0EAB9h.
    ("BIN/DGDI32.DLL", 0x3648, &[0xB8, 0xB9, 0xC2, 0x00, 0x00], &[0xB8, 0xB9, 0xEA, 0x00, 0x00]),    // HDPMI32.EXE et HDPMI32i.EXE : `and ah, not (1+2)` devient `and ah, not (1+2+_NT)` (HDPMI.ASM de la branche du fork,
    // quatre endroits ; HDPMI ne se compile pas sous Linux). Le gestionnaire ring 3 recevait les drapeaux du programme avec
    // NT à 1 ; son IRETD y était un retour de tâche (exception 0Ah ; who_need). `80 E4 FC` (and ah,0FCh) → `80 E4 BC`.
    ("BIN/HDPMI32.EXE", 0x1F5D, &[0x80, 0xE4, 0xFC], &[0x80, 0xE4, 0xBC]),
    ("BIN/HDPMI32.EXE", 0x1FFB, &[0x80, 0xE4, 0xFC], &[0x80, 0xE4, 0xBC]),
    ("BIN/HDPMI32.EXE", 0x2045, &[0x80, 0xE4, 0xFC], &[0x80, 0xE4, 0xBC]),
    ("BIN/HDPMI32.EXE", 0x21BF, &[0x80, 0xE4, 0xFC], &[0x80, 0xE4, 0xBC]),
    ("BIN/HDPMI32i.EXE", 0x1F5D, &[0x80, 0xE4, 0xFC], &[0x80, 0xE4, 0xBC]),
    ("BIN/HDPMI32i.EXE", 0x1FFF, &[0x80, 0xE4, 0xFC], &[0x80, 0xE4, 0xBC]),
    ("BIN/HDPMI32i.EXE", 0x204D, &[0x80, 0xE4, 0xFC], &[0x80, 0xE4, 0xBC]),
    ("BIN/HDPMI32i.EXE", 0x21DB, &[0x80, 0xE4, 0xFC], &[0x80, 0xE4, 0xBC]),
];

/// Applique `HX_PATCHES` à l'installation de HX `dir`.
fn patch_hx(dir: &Path) -> Result<(), String> {
    for (file, at, old, new) in HX_PATCHES {
        let path = dir.join(file);
        let Ok(mut data) = std::fs::read(&path) else { continue };
        if data.get(at..at + old.len()) == Some(old) {
            data[at..at + new.len()].copy_from_slice(new);
            std::fs::write(&path, &data).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// Remplace les binaires officiels de HX par ceux du fork (voir `HX_FORK_FILES`).
fn ensure_fork_files(hx: &Path) {
    for (name, fork_sha, official) in HX_FORK_FILES {
        let path = hx.join("BIN").join(name);
        let replace = match std::fs::read(&path) {
            Ok(current) => official.contains(&format!("{:x}", Sha256::digest(&current)).as_str()),
            // Absent (fichier que HX n'a pas, comme MSVFW32.DLL, dont la liste garde pourtant d'anciennes versions du fork).
            Err(_) => true,
        };
        if !replace {
            continue;
        }
        let url = format!("{HX_FORK_RELEASE}/{name}");
        eprintln!("[win32] downloading {name} of Bare86's HX fork from {url}");
        let tmp = hx.join(format!("BIN/{name}.tmp{}", std::process::id()));
        let result = (|| {
            let status = std::process::Command::new("curl")
                .args(["-fsSL", "--retry", "2", "-o"])
                .arg(&tmp)
                .arg(&url)
                .status()
                .map_err(|e| format!("curl: {e}"))?;
            if !status.success() {
                return Err(format!("download failed ({status})"));
            }
            let data = std::fs::read(&tmp).map_err(|e| e.to_string())?;
            let got = format!("{:x}", Sha256::digest(&data));
            if got != fork_sha {
                return Err(format!("unexpected SHA-256 {got}"));
            }
            std::fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))
        })();
        if let Err(e) = result {
            eprintln!("[win32] {name} of the fork not installed ({e}); keeping HX's own");
        }
        let _ = std::fs::remove_file(&tmp);
    }
}

/// Répertoire de HX, téléchargé et installé s'il manque.
pub fn hx_dir_or_install() -> Result<PathBuf, String> {
    if let Some(d) = hx_dir() {
        patch_hx(&d)?;
        ensure_fork_files(&d);
        ensure_ms_runtime(&d);
        ensure_wine9x(&d);
        ensure_dx7(&d);
        ensure_desktop_16bpp(&d);
        return Ok(d);
    }
    let base = data_dir().ok_or("no home directory")?;
    eprintln!("[win32] downloading HX DOS Extender {HX_VERSION} (Japheth, freeware) from {HX_RELEASE} into {}", base.join("HX").display());
    install_hx(&base)?;
    let dir = hx_dir().ok_or_else(|| "HX: DPMILD32.EXE missing after installation".to_string())?;
    ensure_fork_files(&dir);
    ensure_ms_runtime(&dir);
    ensure_wine9x(&dir);
    ensure_dx7(&dir);
    ensure_desktop_16bpp(&dir);
    Ok(dir)
}

/// Ajoute à `hx/BIN` les DLL d'exécution de Visual C++ 6.0 si `MSVCRT.DLL` y manque (un échec n'empêche pas
/// de lancer le programme : message seulement).
fn ensure_ms_runtime(hx: &Path) {
    let bin = hx.join("BIN");
    if bin.join("MSVCRT.DLL").exists() || bin.join("msvcrt.dll").exists() {
        ensure_crtdll(&bin);
        return;
    }
    eprintln!("[win32] downloading the Visual C++ 6.0 runtime (MSVCRT, MSVCP60, MFC42…, Microsoft) from {MSRT_URL}");
    if let Err(e) = install_ms_runtime(&bin) {
        eprintln!("[win32] Visual C++ runtime: {e} (programs that need MSVCRT.DLL will not start)");
    }
}

/// Ajoute à `hx/BIN` `D3DRM.DLL` et `D3DXOF.DLL` de DirectX 7a si elles y manquent (un échec n'empêche pas de lancer
/// le programme : message seulement).
fn ensure_dx7(hx: &Path) {
    let bin = hx.join("BIN");
    if DX7_FILES.iter().all(|f| bin.join(f.to_ascii_uppercase()).exists()) {
        return;
    }
    eprintln!("[win32] downloading DirectX 7.0a (Direct3D retained mode: D3DRM, D3DXOF, Microsoft) from {DX7_URL}");
    if let Err(e) = install_dx7(&bin) {
        eprintln!("[win32] DirectX 7.0a: {e} (programs that need D3DRM.DLL will not start)");
    }
}

/// Télécharge `DX7Aeng.exe`, vérifie son empreinte et en extrait (cabinet) les DLL de `DX7_FILES`.
fn install_dx7(bin: &Path) -> Result<(), String> {
    let tmp = std::env::temp_dir().join(format!("bare86-dx7{}.exe", std::process::id()));
    let status = std::process::Command::new("curl").args(["-fsSL", "--retry", "2", "-o"]).arg(&tmp).arg(DX7_URL).status().map_err(|e| format!("curl: {e}"))?;
    let data = std::fs::read(&tmp);
    let _ = std::fs::remove_file(&tmp);
    if !status.success() {
        return Err(format!("download failed ({status})"));
    }
    let data = data.map_err(|e| format!("{}: {e}", tmp.display()))?;
    let got = format!("{:x}", Sha256::digest(&data));
    if got != DX7_SHA256 {
        return Err(format!("unexpected SHA-256 {got}"));
    }
    let cab = &data[find_cab(&data).ok_or("no cabinet in the package")?..];
    for name in DX7_FILES {
        let content = cab_file(cab, name)?;
        let out = bin.join(name.to_ascii_uppercase());
        if !out.exists() {
            std::fs::write(&out, &content).map_err(|e| format!("{}: {e}", out.display()))?;
        }
    }
    Ok(())
}

/// Installe wine9x dans `hx/BIN` si `WINED3D.DLL` y manque ou n'est pas celle de `WINE9X_URL` (un échec n'empêche
/// pas de lancer le programme).
fn ensure_wine9x(hx: &Path) {
    let bin = hx.join("BIN");
    // Installation d'essai antérieure : la DirectDraw de wine9x avait pris la place de celle de HX.
    let (dddraw, saved) = (bin.join("DDDRAW.DLL"), bin.join("DDDRAW-HX.DLL"));
    if saved.exists() {
        if std::fs::read(&dddraw).ok() == std::fs::read(bin.join("WINEDD.DLL")).ok() {
            let _ = std::fs::copy(&saved, &dddraw);
        }
        let _ = std::fs::remove_file(&saved);
    }
    let sha_of = |name: &str| std::fs::read(bin.join(name)).ok().map(|d| format!("{:x}", Sha256::digest(&d)));
    match std::fs::read(bin.join("WINED3D.DLL")) {
        Ok(d)
            if format!("{:x}", Sha256::digest(&d)) == WINE9X_WINED3D_SHA256
                && sha_of("WINED8.DLL").as_deref() == Some(WINE9X_WINED8_SHA256)
                && sha_of("WINEDD.DLL").as_deref() == Some(WINE9X_WINEDD_SHA256) =>
        {
            return
        }
        // BARE86_KEEP_WINE9X (diagnostic) : wine9x compilé à la main (traces) gardé tel quel.
        Ok(_) if std::env::var_os("BARE86_KEEP_WINE9X").is_some() => return,
        Ok(_) => eprintln!("[win32] updating wine9x"),
        Err(_) => {}
    }
    eprintln!("[win32] downloading wine9x (WineD3D for Windows 9x, LGPL: DirectDraw and Direct3D over OpenGL) from {WINE9X_URL}");
    if let Err(e) = install_wine9x(&bin) {
        eprintln!("[win32] wine9x: {e} (programs that need Direct3D will not start)");
    }
}

fn install_wine9x(bin: &Path) -> Result<(), String> {
    let tmp = std::env::temp_dir().join(format!("bare86-wine9x{}.zip", std::process::id()));
    let status = std::process::Command::new("curl").args(["-fsSL", "--retry", "2", "-o"]).arg(&tmp).arg(WINE9X_URL).status().map_err(|e| format!("curl: {e}"))?;
    let data = std::fs::read(&tmp);
    let _ = std::fs::remove_file(&tmp);
    if !status.success() {
        return Err(format!("download failed ({status})"));
    }
    let data = data.map_err(|e| format!("{}: {e}", tmp.display()))?;
    let got = format!("{:x}", Sha256::digest(&data));
    if got != WINE9X_SHA256 {
        return Err(format!("unexpected SHA-256 {got}"));
    }
    let files = unzip(&data)?;
    let content = |name: &str| {
        files
            .iter()
            .find(|(p, _)| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case(name)))
            .map(|(_, c)| c.clone())
            .ok_or_else(|| format!("{name} missing from the archive"))
    };
    // WINED3D.DLL est écrite en dernier : elle marque l'installation complète.
    for (src, dst) in WINE9X_FILES.iter().rev() {
        std::fs::write(bin.join(dst), content(src)?).map_err(|e| format!("{dst}: {e}"))?;
    }
    if let Ok(license) = content("license.txt") {
        let _ = std::fs::write(bin.join("WINE9X.TXT"), license);
    }
    Ok(())
}

/// Bureau de HX en 16 bits (`HXGUIHLP.INI`, `bpp=8` à l'installation de HX) : Direct3D ne rend pas en 256 couleurs
/// (wine9x refuse une surface de rendu à palette), et un PC de 1998-2002 était en 16 ou 32 bits. Les programmes en
/// 256 couleurs changent eux-mêmes de mode (DirectDraw `SetDisplayMode`).
fn ensure_desktop_16bpp(hx: &Path) {
    let ini = hx.join("BIN").join("HXGUIHLP.INI");
    let Ok(text) = std::fs::read_to_string(&ini) else { return };
    if text.lines().any(|l| l.trim() == "bpp=8") {
        let new: String = text.split_inclusive('\n').map(|l| if l.trim() == "bpp=8" { l.replacen("bpp=8", "bpp=16", 1) } else { l.to_string() }).collect();
        if let Err(e) = std::fs::write(&ini, new) {
            eprintln!("[win32] HXGUIHLP.INI: {e}");
        }
    }
}

/// `CRTDLL.DLL` fabriquée à partir de `MSVCRT.DLL` (voir `crtdll`) si elle manque, si elle n'est qu'une copie de
/// MSVCRT (installations antérieures : il lui manquait `_fmode_dll`, `__GetMainArgs`…) ou si c'est une fabrication
/// antérieure différente (avant `_stat`/`_fstat` au format de CRTDLL, par exemple). Une autre CRTDLL reste.
fn ensure_crtdll(bin: &Path) {
    let Ok(msvcrt) = std::fs::read(bin.join("MSVCRT.DLL")) else { return };
    let path = bin.join("CRTDLL.DLL");
    let current = std::fs::read(&path).ok();
    if current.as_ref().is_some_and(|c| *c != msvcrt && !crate::crtdll::is_fabricated(c)) {
        return;
    }
    match crate::crtdll::from_msvcrt(&msvcrt) {
        Ok(dll) if current.as_ref() == Some(&dll) => {}
        Ok(dll) => {
            if let Err(e) = std::fs::write(&path, dll) {
                eprintln!("[win32] CRTDLL.DLL: {e}");
            }
        }
        Err(e) => eprintln!("[win32] CRTDLL.DLL: {e}"),
    }
}

/// Position d'un cabinet CAB (`MSCF`, réservé à zéro, taille plausible) dans `data`.
fn find_cab(data: &[u8]) -> Option<usize> {
    let u32_at = |o: usize| data.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    (0..data.len().saturating_sub(16)).find(|&o| &data[o..o + 4] == b"MSCF" && u32_at(o + 4) == Some(0) && u32_at(o + 8).is_some_and(|n| o + n <= data.len()))
}

/// Contenu du fichier `name` (sans tenir compte de la casse) d'un cabinet.
fn cab_file(cab_data: &[u8], name: &str) -> Result<Vec<u8>, String> {
    let mut cab = cab::Cabinet::new(std::io::Cursor::new(cab_data)).map_err(|e| format!("cab: {e}"))?;
    let found = cab
        .folder_entries()
        .flat_map(|f| f.file_entries().map(|e| e.name().to_string()).collect::<Vec<_>>())
        .find(|n| n.eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("cab: {name} not found"))?;
    let mut out = Vec::new();
    std::io::Read::read_to_end(&mut cab.read_file(&found).map_err(|e| format!("cab: {found}: {e}"))?, &mut out).map_err(|e| format!("cab: {found}: {e}"))?;
    Ok(out)
}

/// Télécharge `vc6redistsetup_enu.exe`, vérifie son empreinte, en extrait (deux cabinets imbriqués, compression LZX)
/// les DLL de `MSRT_FILES` et les écrit dans `bin`, sans écraser un fichier existant. `CRTDLL.DLL` (la bibliothèque C
/// de Windows 95, absente de HX) est fabriquée à partir de `MSVCRT.DLL` (voir `crtdll`).
fn install_ms_runtime(bin: &Path) -> Result<(), String> {
    let tmp = std::env::temp_dir().join(format!("bare86-msrt{}.exe", std::process::id()));
    let status = std::process::Command::new("curl").args(["-fsSL", "--retry", "2", "-o"]).arg(&tmp).arg(MSRT_URL).status().map_err(|e| format!("curl: {e}"))?;
    let data = std::fs::read(&tmp);
    let _ = std::fs::remove_file(&tmp);
    if !status.success() {
        return Err(format!("download failed ({status})"));
    }
    let data = data.map_err(|e| format!("{}: {e}", tmp.display()))?;
    let got = format!("{:x}", Sha256::digest(&data));
    if got != MSRT_SHA256 {
        return Err(format!("unexpected SHA-256 {got}"));
    }
    let outer = &data[find_cab(&data).ok_or("no cabinet in the package")?..];
    let inner = cab_file(outer, "vcredist.exe")?;
    let inner_cab = &inner[find_cab(&inner).ok_or("no inner cabinet in the package")?..];
    for name in MSRT_FILES {
        let content = cab_file(inner_cab, name)?;
        let out = bin.join(name.to_ascii_uppercase());
        if !out.exists() {
            std::fs::write(&out, &content).map_err(|e| format!("{}: {e}", out.display()))?;
        }
        if name == "msvcrt.dll" && !bin.join("CRTDLL.DLL").exists() {
            std::fs::write(bin.join("CRTDLL.DLL"), crate::crtdll::from_msvcrt(&content)?).map_err(|e| format!("CRTDLL.DLL: {e}"))?;
        }
    }
    Ok(())
}

/// Télécharge, vérifie et décompresse les archives de HX dans `base/HX`
/// (dans un répertoire temporaire d'abord : une installation interrompue ne
/// laisse pas de HX à moitié).
fn install_hx(base: &Path) -> Result<(), String> {
    std::fs::create_dir_all(base).map_err(|e| format!("{}: {e}", base.display()))?;
    let tmp = base.join(format!("HX.tmp{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let result = (|| {
        for (name, sha) in HX_ARCHIVES {
            let zip = tmp.join(name);
            let status = std::process::Command::new("curl")
                .args(["-fsSL", "--retry", "2", "-o"])
                .arg(&zip)
                .arg(format!("{HX_RELEASE}/{name}"))
                .status()
                .map_err(|e| format!("curl: {e}"))?;
            if !status.success() {
                return Err(format!("{name}: download failed ({status})"));
            }
            let data = std::fs::read(&zip).map_err(|e| format!("{name}: {e}"))?;
            let got = format!("{:x}", Sha256::digest(&data));
            if got != sha {
                return Err(format!("{name}: unexpected SHA-256 {got}"));
            }
            for (path, content) in unzip(&data)? {
                let out = tmp.join("HX").join(&path);
                if let Some(parent) = out.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                std::fs::write(&out, content).map_err(|e| format!("{}: {e}", out.display()))?;
            }
            let _ = std::fs::remove_file(&zip);
        }
        patch_hx(&tmp.join("HX"))?;
        let dest = base.join("HX");
        let _ = std::fs::remove_dir_all(&dest);
        std::fs::rename(tmp.join("HX"), &dest).map_err(|e| format!("{}: {e}", dest.display()))
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

/// Extendeur servi sous le nom `DOS4GW.EXE` quand le programme n'en a pas : DOS/4GW si `--install-runtime` l'a
/// installé (et sans `--dos32a`), sinon DOS/32A.
pub fn extender() -> Option<&'static [u8]> {
    static DOS4GW: std::sync::OnceLock<Option<&'static [u8]>> = std::sync::OnceLock::new();
    if !PREFER_DOS32A.load(std::sync::atomic::Ordering::Relaxed)
        && let Some(exe) = *DOS4GW.get_or_init(|| {
            let data = std::fs::read(data_dir()?.join("DOS4GW").join("DOS4GW.EXE")).ok()?;
            Some(Box::leak(data.into_boxed_slice()))
        })
    {
        return Some(exe);
    }
    dos32a()
}

/// Télécharge DOS/4GW dans `DOS4GW/` s'il n'y est pas ; rend son chemin.
pub fn dos4gw_or_install() -> Result<PathBuf, String> {
    let dir = data_dir().ok_or("no home directory")?.join("DOS4GW");
    let exe = dir.join("DOS4GW.EXE");
    if exe.is_file() {
        return Ok(exe);
    }
    eprintln!(
        "[dos4gw] downloading DOS/4GW 1.97 (Tenberry Software, not free software) as distributed by Open Watcom, from {DOS4GW_URL} into {}",
        dir.display()
    );
    let data = download_checked(&dir, "dos4gw", DOS4GW_URL, DOS4GW_SHA256)?;
    write_atomic(&exe, &data)?;
    Ok(exe)
}

/// Contenu de `url`, téléchargé par curl (fichier provisoire dans `dir`) et vérifié.
fn download_checked(dir: &std::path::Path, name: &str, url: &str, sha256: &str) -> Result<Vec<u8>, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let part = dir.join(format!("{name}.tmp{}", std::process::id()));
    let status = std::process::Command::new("curl")
        .args(["-fsSL", "--retry", "2", "-o"])
        .arg(&part)
        .arg(url)
        .status()
        .map_err(|e| format!("curl: {e}"))?;
    let data = std::fs::read(&part);
    let _ = std::fs::remove_file(&part);
    if !status.success() {
        return Err(format!("download failed ({status})"));
    }
    let data = data.map_err(|e| format!("{}: {e}", part.display()))?;
    let got = format!("{:x}", Sha256::digest(&data));
    if got != sha256 {
        return Err(format!("unexpected SHA-256 {got}"));
    }
    Ok(data)
}

fn write_atomic(path: &std::path::Path, data: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, data).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Contenu de DOS32A.EXE (servi sous le nom DOS4GW.EXE), téléchargé et
/// installé dans `DOS32A/` au premier besoin ; `None` si c'est impossible
/// (message affiché une fois).
pub fn dos32a() -> Option<&'static [u8]> {
    static EXE: std::sync::OnceLock<Option<&'static [u8]>> = std::sync::OnceLock::new();
    *EXE.get_or_init(|| match dos32a_load() {
        Ok(data) => Some(Box::leak(data.into_boxed_slice())),
        Err(e) => {
            eprintln!("[dos4gw] DOS/32A: {e}");
            None
        }
    })
}

fn dos32a_load() -> Result<Vec<u8>, String> {
    let dir = data_dir().ok_or("no home directory")?.join("DOS32A");
    let exe = dir.join("DOS32A.EXE");
    if let Ok(data) = std::fs::read(&exe) {
        return Ok(data);
    }
    eprintln!("[dos4gw] DOS4GW.EXE missing: downloading DOS/32A 9.1.2 (Narech K., BSD-style licence) from {DOS32A_URL} into {}", dir.display());
    let data = download_checked(&dir, "dos32a.zip", DOS32A_URL, DOS32A_SHA256)?;
    let files = unzip(&data)?;
    let get = |name: &str| files.iter().find(|(p, _)| p.to_string_lossy().eq_ignore_ascii_case(name)).map(|(_, d)| d.clone());
    let bin = get("BIN/DOS32A.EXE").ok_or("BIN/DOS32A.EXE missing from the package")?;
    if let Some(licence) = get("DOC/DOS32A/LICENSE") {
        let _ = std::fs::write(dir.join("LICENSE"), licence);
    }
    write_atomic(&exe, &bin)?;
    Ok(bin)
}

/// Fichiers d'une archive zip (stockés ou « deflate »), d'après son
/// répertoire central. Les chemins sont vérifiés : relatifs, sans « .. ».
pub(crate) fn unzip(data: &[u8]) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let u16_at = |o: usize| data.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
    let u32_at = |o: usize| data.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let bad = || "zip: corrupt archive".to_string();
    // Fin du répertoire central : signature 06054B50, cherchée depuis la fin.
    let eocd = (0..data.len().saturating_sub(21)).rev().find(|&o| u32_at(o) == Some(0x0605_4B50)).ok_or_else(bad)?;
    let count = u16_at(eocd + 10).ok_or_else(bad)?;
    let mut at = u32_at(eocd + 16).ok_or_else(bad)?;
    let mut files = Vec::new();
    for _ in 0..count {
        if u32_at(at) != Some(0x0201_4B50) {
            return Err(bad());
        }
        let method = u16_at(at + 10).ok_or_else(bad)?;
        let csize = u32_at(at + 20).ok_or_else(bad)?;
        let size = u32_at(at + 24).ok_or_else(bad)?;
        let (nlen, xlen, clen) = (u16_at(at + 28).ok_or_else(bad)?, u16_at(at + 30).ok_or_else(bad)?, u16_at(at + 32).ok_or_else(bad)?);
        let local = u32_at(at + 42).ok_or_else(bad)?;
        let name = String::from_utf8_lossy(data.get(at + 46..at + 46 + nlen).ok_or_else(bad)?).replace('\\', "/");
        at += 46 + nlen + xlen + clen;
        if name.ends_with('/') {
            continue;
        }
        let path = PathBuf::from(&name);
        if path.is_absolute() || path.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
            return Err(format!("zip: unsafe path {name}"));
        }
        let start = local + 30 + u16_at(local + 26).ok_or_else(bad)? + u16_at(local + 28).ok_or_else(bad)?;
        let raw = data.get(start..start + csize).ok_or_else(bad)?;
        let content = match method {
            0 => raw.to_vec(),
            8 => {
                let mut out = Vec::with_capacity(size);
                std::io::Read::read_to_end(&mut flate2::read::DeflateDecoder::new(raw), &mut out).map_err(|e| format!("zip: {name}: {e}"))?;
                out
            }
            m => return Err(format!("zip: {name}: unsupported method {m}")),
        };
        if content.len() != size {
            return Err(format!("zip: {name}: wrong size"));
        }
        files.push((path, content));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `bpp=8` de `HXGUIHLP.INI` devient `bpp=16` ; le reste du fichier (fins de ligne CR LF, commentaires) ne change pas.
    #[test]
    fn desktop_goes_to_16_bits() {
        let dir = std::env::temp_dir().join(format!("bare86-ini-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("BIN")).unwrap();
        let ini = dir.join("BIN").join("HXGUIHLP.INI");
        std::fs::write(&ini, "[display]\r\nxres=800\r\n;bpp=8 is the default\r\nbpp=8\r\n").unwrap();
        ensure_desktop_16bpp(&dir);
        let text = std::fs::read_to_string(&ini).unwrap();
        ensure_desktop_16bpp(&dir);
        let again = std::fs::read_to_string(&ini).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(text, "[display]\r\nxres=800\r\n;bpp=8 is the default\r\nbpp=16\r\n");
        assert_eq!(again, text);
    }

    /// Archive faite à la main : un fichier stocké, un compressé.
    #[test]
    fn unzip_stored_and_deflated() {
        use std::io::Write;
        let mut deflated = Vec::new();
        let mut enc = flate2::write::DeflateEncoder::new(&mut deflated, flate2::Compression::default());
        enc.write_all(b"hello hello hello hello").unwrap();
        enc.finish().unwrap();
        let entries: [(&str, u16, &[u8], usize); 2] = [("BIN/A.TXT", 0, b"abc", 3), ("DOC/B.TXT", 8, &deflated, 23)];
        let mut zip = Vec::new();
        let mut central = Vec::new();
        for (name, method, data, size) in entries {
            let local = zip.len() as u32;
            zip.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
            zip.extend_from_slice(&[0; 4]);
            zip.extend_from_slice(&method.to_le_bytes());
            zip.extend_from_slice(&[0; 8]);
            zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
            zip.extend_from_slice(&(size as u32).to_le_bytes());
            zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
            zip.extend_from_slice(&[0; 2]);
            zip.extend_from_slice(name.as_bytes());
            zip.extend_from_slice(data);
            central.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
            central.extend_from_slice(&[0; 6]);
            central.extend_from_slice(&method.to_le_bytes());
            central.extend_from_slice(&[0; 8]);
            central.extend_from_slice(&(data.len() as u32).to_le_bytes());
            central.extend_from_slice(&(size as u32).to_le_bytes());
            central.extend_from_slice(&(name.len() as u16).to_le_bytes());
            central.extend_from_slice(&[0; 12]);
            central.extend_from_slice(&local.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let cd = zip.len() as u32;
        zip.extend_from_slice(&central);
        zip.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
        zip.extend_from_slice(&[0; 6]);
        zip.extend_from_slice(&2u16.to_le_bytes());
        zip.extend_from_slice(&(central.len() as u32).to_le_bytes());
        zip.extend_from_slice(&cd.to_le_bytes());
        zip.extend_from_slice(&[0; 2]);
        let files = unzip(&zip).unwrap();
        assert_eq!(files[0], (PathBuf::from("BIN/A.TXT"), b"abc".to_vec()));
        assert_eq!(files[1].1, b"hello hello hello hello");
    }

    #[test]
    fn hdpmi_patch_clears_nt_and_is_idempotent() {
        let dir = std::env::temp_dir().join(format!("bare86-hdpmi-patch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("BIN")).unwrap();
        for name in ["BIN/HDPMI32.EXE", "BIN/HDPMI32i.EXE"] {
            let mut data = vec![0u8; 0x2200];
            for (file, at, old, _) in HX_PATCHES {
                if file == name {
                    data[at..at + old.len()].copy_from_slice(old);
                }
            }
            std::fs::write(dir.join(name), data).unwrap();
        }
        patch_hx(&dir).unwrap();
        patch_hx(&dir).unwrap();
        for (file, at, _, new) in HX_PATCHES {
            if file.contains("HDPMI") {
                let data = std::fs::read(dir.join(file)).unwrap();
                assert_eq!(&data[at..at + new.len()], new, "{file} at {at:#x}");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
