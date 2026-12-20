// SPDX-License-Identifier: GPL-3.0-or-later
//! Fichier produit par guest/opengl32/gen.py : ne pas modifier.
#![allow(non_upper_case_globals, non_snake_case, clippy::all)]

use std::ffi::c_void;

/// Numéros des commandes (ordre de gl11.txt).
pub mod op {
    pub const glClearIndex: u16 = 1;
    pub const glClearColor: u16 = 2;
    pub const glClear: u16 = 3;
    pub const glIndexMask: u16 = 4;
    pub const glColorMask: u16 = 5;
    pub const glAlphaFunc: u16 = 6;
    pub const glBlendFunc: u16 = 7;
    pub const glLogicOp: u16 = 8;
    pub const glCullFace: u16 = 9;
    pub const glFrontFace: u16 = 10;
    pub const glPointSize: u16 = 11;
    pub const glLineWidth: u16 = 12;
    pub const glLineStipple: u16 = 13;
    pub const glPolygonMode: u16 = 14;
    pub const glPolygonOffset: u16 = 15;
    pub const glPolygonStipple: u16 = 16;
    pub const glGetPolygonStipple: u16 = 17;
    pub const glEdgeFlag: u16 = 18;
    pub const glEdgeFlagv: u16 = 19;
    pub const glScissor: u16 = 20;
    pub const glClipPlane: u16 = 21;
    pub const glGetClipPlane: u16 = 22;
    pub const glDrawBuffer: u16 = 23;
    pub const glReadBuffer: u16 = 24;
    pub const glEnable: u16 = 25;
    pub const glDisable: u16 = 26;
    pub const glIsEnabled: u16 = 27;
    pub const glEnableClientState: u16 = 28;
    pub const glDisableClientState: u16 = 29;
    pub const glGetBooleanv: u16 = 30;
    pub const glGetDoublev: u16 = 31;
    pub const glGetFloatv: u16 = 32;
    pub const glGetIntegerv: u16 = 33;
    pub const glPushAttrib: u16 = 34;
    pub const glPopAttrib: u16 = 35;
    pub const glPushClientAttrib: u16 = 36;
    pub const glPopClientAttrib: u16 = 37;
    pub const glRenderMode: u16 = 38;
    pub const glGetError: u16 = 39;
    pub const glGetString: u16 = 40;
    pub const glFinish: u16 = 41;
    pub const glFlush: u16 = 42;
    pub const glHint: u16 = 43;
    pub const glClearDepth: u16 = 44;
    pub const glDepthFunc: u16 = 45;
    pub const glDepthMask: u16 = 46;
    pub const glDepthRange: u16 = 47;
    pub const glClearAccum: u16 = 48;
    pub const glAccum: u16 = 49;
    pub const glMatrixMode: u16 = 50;
    pub const glOrtho: u16 = 51;
    pub const glFrustum: u16 = 52;
    pub const glViewport: u16 = 53;
    pub const glPushMatrix: u16 = 54;
    pub const glPopMatrix: u16 = 55;
    pub const glLoadIdentity: u16 = 56;
    pub const glLoadMatrixd: u16 = 57;
    pub const glLoadMatrixf: u16 = 58;
    pub const glMultMatrixd: u16 = 59;
    pub const glMultMatrixf: u16 = 60;
    pub const glRotated: u16 = 61;
    pub const glRotatef: u16 = 62;
    pub const glScaled: u16 = 63;
    pub const glScalef: u16 = 64;
    pub const glTranslated: u16 = 65;
    pub const glTranslatef: u16 = 66;
    pub const glIsList: u16 = 67;
    pub const glDeleteLists: u16 = 68;
    pub const glGenLists: u16 = 69;
    pub const glNewList: u16 = 70;
    pub const glEndList: u16 = 71;
    pub const glCallList: u16 = 72;
    pub const glCallLists: u16 = 73;
    pub const glListBase: u16 = 74;
    pub const glBegin: u16 = 75;
    pub const glEnd: u16 = 76;
    pub const glVertex2d: u16 = 77;
    pub const glVertex2f: u16 = 78;
    pub const glVertex2i: u16 = 79;
    pub const glVertex2s: u16 = 80;
    pub const glVertex3d: u16 = 81;
    pub const glVertex3f: u16 = 82;
    pub const glVertex3i: u16 = 83;
    pub const glVertex3s: u16 = 84;
    pub const glVertex4d: u16 = 85;
    pub const glVertex4f: u16 = 86;
    pub const glVertex4i: u16 = 87;
    pub const glVertex4s: u16 = 88;
    pub const glVertex2dv: u16 = 89;
    pub const glVertex2fv: u16 = 90;
    pub const glVertex2iv: u16 = 91;
    pub const glVertex2sv: u16 = 92;
    pub const glVertex3dv: u16 = 93;
    pub const glVertex3fv: u16 = 94;
    pub const glVertex3iv: u16 = 95;
    pub const glVertex3sv: u16 = 96;
    pub const glVertex4dv: u16 = 97;
    pub const glVertex4fv: u16 = 98;
    pub const glVertex4iv: u16 = 99;
    pub const glVertex4sv: u16 = 100;
    pub const glNormal3b: u16 = 101;
    pub const glNormal3d: u16 = 102;
    pub const glNormal3f: u16 = 103;
    pub const glNormal3i: u16 = 104;
    pub const glNormal3s: u16 = 105;
    pub const glNormal3bv: u16 = 106;
    pub const glNormal3dv: u16 = 107;
    pub const glNormal3fv: u16 = 108;
    pub const glNormal3iv: u16 = 109;
    pub const glNormal3sv: u16 = 110;
    pub const glIndexd: u16 = 111;
    pub const glIndexf: u16 = 112;
    pub const glIndexi: u16 = 113;
    pub const glIndexs: u16 = 114;
    pub const glIndexub: u16 = 115;
    pub const glIndexdv: u16 = 116;
    pub const glIndexfv: u16 = 117;
    pub const glIndexiv: u16 = 118;
    pub const glIndexsv: u16 = 119;
    pub const glIndexubv: u16 = 120;
    pub const glColor3b: u16 = 121;
    pub const glColor3d: u16 = 122;
    pub const glColor3f: u16 = 123;
    pub const glColor3i: u16 = 124;
    pub const glColor3s: u16 = 125;
    pub const glColor3ub: u16 = 126;
    pub const glColor3ui: u16 = 127;
    pub const glColor3us: u16 = 128;
    pub const glColor4b: u16 = 129;
    pub const glColor4d: u16 = 130;
    pub const glColor4f: u16 = 131;
    pub const glColor4i: u16 = 132;
    pub const glColor4s: u16 = 133;
    pub const glColor4ub: u16 = 134;
    pub const glColor4ui: u16 = 135;
    pub const glColor4us: u16 = 136;
    pub const glColor3bv: u16 = 137;
    pub const glColor3dv: u16 = 138;
    pub const glColor3fv: u16 = 139;
    pub const glColor3iv: u16 = 140;
    pub const glColor3sv: u16 = 141;
    pub const glColor3ubv: u16 = 142;
    pub const glColor3uiv: u16 = 143;
    pub const glColor3usv: u16 = 144;
    pub const glColor4bv: u16 = 145;
    pub const glColor4dv: u16 = 146;
    pub const glColor4fv: u16 = 147;
    pub const glColor4iv: u16 = 148;
    pub const glColor4sv: u16 = 149;
    pub const glColor4ubv: u16 = 150;
    pub const glColor4uiv: u16 = 151;
    pub const glColor4usv: u16 = 152;
    pub const glTexCoord1d: u16 = 153;
    pub const glTexCoord1f: u16 = 154;
    pub const glTexCoord1i: u16 = 155;
    pub const glTexCoord1s: u16 = 156;
    pub const glTexCoord2d: u16 = 157;
    pub const glTexCoord2f: u16 = 158;
    pub const glTexCoord2i: u16 = 159;
    pub const glTexCoord2s: u16 = 160;
    pub const glTexCoord3d: u16 = 161;
    pub const glTexCoord3f: u16 = 162;
    pub const glTexCoord3i: u16 = 163;
    pub const glTexCoord3s: u16 = 164;
    pub const glTexCoord4d: u16 = 165;
    pub const glTexCoord4f: u16 = 166;
    pub const glTexCoord4i: u16 = 167;
    pub const glTexCoord4s: u16 = 168;
    pub const glTexCoord1dv: u16 = 169;
    pub const glTexCoord1fv: u16 = 170;
    pub const glTexCoord1iv: u16 = 171;
    pub const glTexCoord1sv: u16 = 172;
    pub const glTexCoord2dv: u16 = 173;
    pub const glTexCoord2fv: u16 = 174;
    pub const glTexCoord2iv: u16 = 175;
    pub const glTexCoord2sv: u16 = 176;
    pub const glTexCoord3dv: u16 = 177;
    pub const glTexCoord3fv: u16 = 178;
    pub const glTexCoord3iv: u16 = 179;
    pub const glTexCoord3sv: u16 = 180;
    pub const glTexCoord4dv: u16 = 181;
    pub const glTexCoord4fv: u16 = 182;
    pub const glTexCoord4iv: u16 = 183;
    pub const glTexCoord4sv: u16 = 184;
    pub const glRasterPos2d: u16 = 185;
    pub const glRasterPos2f: u16 = 186;
    pub const glRasterPos2i: u16 = 187;
    pub const glRasterPos2s: u16 = 188;
    pub const glRasterPos3d: u16 = 189;
    pub const glRasterPos3f: u16 = 190;
    pub const glRasterPos3i: u16 = 191;
    pub const glRasterPos3s: u16 = 192;
    pub const glRasterPos4d: u16 = 193;
    pub const glRasterPos4f: u16 = 194;
    pub const glRasterPos4i: u16 = 195;
    pub const glRasterPos4s: u16 = 196;
    pub const glRasterPos2dv: u16 = 197;
    pub const glRasterPos2fv: u16 = 198;
    pub const glRasterPos2iv: u16 = 199;
    pub const glRasterPos2sv: u16 = 200;
    pub const glRasterPos3dv: u16 = 201;
    pub const glRasterPos3fv: u16 = 202;
    pub const glRasterPos3iv: u16 = 203;
    pub const glRasterPos3sv: u16 = 204;
    pub const glRasterPos4dv: u16 = 205;
    pub const glRasterPos4fv: u16 = 206;
    pub const glRasterPos4iv: u16 = 207;
    pub const glRasterPos4sv: u16 = 208;
    pub const glRectd: u16 = 209;
    pub const glRectf: u16 = 210;
    pub const glRecti: u16 = 211;
    pub const glRects: u16 = 212;
    pub const glRectdv: u16 = 213;
    pub const glRectfv: u16 = 214;
    pub const glRectiv: u16 = 215;
    pub const glRectsv: u16 = 216;
    pub const glVertexPointer: u16 = 217;
    pub const glNormalPointer: u16 = 218;
    pub const glColorPointer: u16 = 219;
    pub const glIndexPointer: u16 = 220;
    pub const glTexCoordPointer: u16 = 221;
    pub const glEdgeFlagPointer: u16 = 222;
    pub const glGetPointerv: u16 = 223;
    pub const glArrayElement: u16 = 224;
    pub const glDrawArrays: u16 = 225;
    pub const glDrawElements: u16 = 226;
    pub const glInterleavedArrays: u16 = 227;
    pub const glShadeModel: u16 = 228;
    pub const glLightf: u16 = 229;
    pub const glLighti: u16 = 230;
    pub const glLightfv: u16 = 231;
    pub const glLightiv: u16 = 232;
    pub const glGetLightfv: u16 = 233;
    pub const glGetLightiv: u16 = 234;
    pub const glLightModelf: u16 = 235;
    pub const glLightModeli: u16 = 236;
    pub const glLightModelfv: u16 = 237;
    pub const glLightModeliv: u16 = 238;
    pub const glMaterialf: u16 = 239;
    pub const glMateriali: u16 = 240;
    pub const glMaterialfv: u16 = 241;
    pub const glMaterialiv: u16 = 242;
    pub const glGetMaterialfv: u16 = 243;
    pub const glGetMaterialiv: u16 = 244;
    pub const glColorMaterial: u16 = 245;
    pub const glPixelZoom: u16 = 246;
    pub const glPixelStoref: u16 = 247;
    pub const glPixelStorei: u16 = 248;
    pub const glPixelTransferf: u16 = 249;
    pub const glPixelTransferi: u16 = 250;
    pub const glPixelMapfv: u16 = 251;
    pub const glPixelMapuiv: u16 = 252;
    pub const glPixelMapusv: u16 = 253;
    pub const glGetPixelMapfv: u16 = 254;
    pub const glGetPixelMapuiv: u16 = 255;
    pub const glGetPixelMapusv: u16 = 256;
    pub const glBitmap: u16 = 257;
    pub const glReadPixels: u16 = 258;
    pub const glDrawPixels: u16 = 259;
    pub const glCopyPixels: u16 = 260;
    pub const glStencilFunc: u16 = 261;
    pub const glStencilMask: u16 = 262;
    pub const glStencilOp: u16 = 263;
    pub const glClearStencil: u16 = 264;
    pub const glTexGend: u16 = 265;
    pub const glTexGenf: u16 = 266;
    pub const glTexGeni: u16 = 267;
    pub const glTexGendv: u16 = 268;
    pub const glTexGenfv: u16 = 269;
    pub const glTexGeniv: u16 = 270;
    pub const glGetTexGendv: u16 = 271;
    pub const glGetTexGenfv: u16 = 272;
    pub const glGetTexGeniv: u16 = 273;
    pub const glTexEnvf: u16 = 274;
    pub const glTexEnvi: u16 = 275;
    pub const glTexEnvfv: u16 = 276;
    pub const glTexEnviv: u16 = 277;
    pub const glGetTexEnvfv: u16 = 278;
    pub const glGetTexEnviv: u16 = 279;
    pub const glTexParameterf: u16 = 280;
    pub const glTexParameteri: u16 = 281;
    pub const glTexParameterfv: u16 = 282;
    pub const glTexParameteriv: u16 = 283;
    pub const glGetTexParameterfv: u16 = 284;
    pub const glGetTexParameteriv: u16 = 285;
    pub const glGetTexLevelParameterfv: u16 = 286;
    pub const glGetTexLevelParameteriv: u16 = 287;
    pub const glTexImage1D: u16 = 288;
    pub const glTexImage2D: u16 = 289;
    pub const glGetTexImage: u16 = 290;
    pub const glGenTextures: u16 = 291;
    pub const glDeleteTextures: u16 = 292;
    pub const glBindTexture: u16 = 293;
    pub const glPrioritizeTextures: u16 = 294;
    pub const glAreTexturesResident: u16 = 295;
    pub const glIsTexture: u16 = 296;
    pub const glTexSubImage1D: u16 = 297;
    pub const glTexSubImage2D: u16 = 298;
    pub const glCopyTexImage1D: u16 = 299;
    pub const glCopyTexImage2D: u16 = 300;
    pub const glCopyTexSubImage1D: u16 = 301;
    pub const glCopyTexSubImage2D: u16 = 302;
    pub const glMap1d: u16 = 303;
    pub const glMap1f: u16 = 304;
    pub const glMap2d: u16 = 305;
    pub const glMap2f: u16 = 306;
    pub const glGetMapdv: u16 = 307;
    pub const glGetMapfv: u16 = 308;
    pub const glGetMapiv: u16 = 309;
    pub const glEvalCoord1d: u16 = 310;
    pub const glEvalCoord1f: u16 = 311;
    pub const glEvalCoord1dv: u16 = 312;
    pub const glEvalCoord1fv: u16 = 313;
    pub const glEvalCoord2d: u16 = 314;
    pub const glEvalCoord2f: u16 = 315;
    pub const glEvalCoord2dv: u16 = 316;
    pub const glEvalCoord2fv: u16 = 317;
    pub const glMapGrid1d: u16 = 318;
    pub const glMapGrid1f: u16 = 319;
    pub const glMapGrid2d: u16 = 320;
    pub const glMapGrid2f: u16 = 321;
    pub const glEvalPoint1: u16 = 322;
    pub const glEvalPoint2: u16 = 323;
    pub const glEvalMesh1: u16 = 324;
    pub const glEvalMesh2: u16 = 325;
    pub const glFogf: u16 = 326;
    pub const glFogi: u16 = 327;
    pub const glFogfv: u16 = 328;
    pub const glFogiv: u16 = 329;
    pub const glFeedbackBuffer: u16 = 330;
    pub const glPassThrough: u16 = 331;
    pub const glSelectBuffer: u16 = 332;
    pub const glInitNames: u16 = 333;
    pub const glLoadName: u16 = 334;
    pub const glPushName: u16 = 335;
    pub const glPopName: u16 = 336;
    pub const COUNT: u16 = 336;
}

/// Noms des fonctions, par numéro de commande moins un.
pub const NAMES: [&str; 336] = [
    "glClearIndex",
    "glClearColor",
    "glClear",
    "glIndexMask",
    "glColorMask",
    "glAlphaFunc",
    "glBlendFunc",
    "glLogicOp",
    "glCullFace",
    "glFrontFace",
    "glPointSize",
    "glLineWidth",
    "glLineStipple",
    "glPolygonMode",
    "glPolygonOffset",
    "glPolygonStipple",
    "glGetPolygonStipple",
    "glEdgeFlag",
    "glEdgeFlagv",
    "glScissor",
    "glClipPlane",
    "glGetClipPlane",
    "glDrawBuffer",
    "glReadBuffer",
    "glEnable",
    "glDisable",
    "glIsEnabled",
    "glEnableClientState",
    "glDisableClientState",
    "glGetBooleanv",
    "glGetDoublev",
    "glGetFloatv",
    "glGetIntegerv",
    "glPushAttrib",
    "glPopAttrib",
    "glPushClientAttrib",
    "glPopClientAttrib",
    "glRenderMode",
    "glGetError",
    "glGetString",
    "glFinish",
    "glFlush",
    "glHint",
    "glClearDepth",
    "glDepthFunc",
    "glDepthMask",
    "glDepthRange",
    "glClearAccum",
    "glAccum",
    "glMatrixMode",
    "glOrtho",
    "glFrustum",
    "glViewport",
    "glPushMatrix",
    "glPopMatrix",
    "glLoadIdentity",
    "glLoadMatrixd",
    "glLoadMatrixf",
    "glMultMatrixd",
    "glMultMatrixf",
    "glRotated",
    "glRotatef",
    "glScaled",
    "glScalef",
    "glTranslated",
    "glTranslatef",
    "glIsList",
    "glDeleteLists",
    "glGenLists",
    "glNewList",
    "glEndList",
    "glCallList",
    "glCallLists",
    "glListBase",
    "glBegin",
    "glEnd",
    "glVertex2d",
    "glVertex2f",
    "glVertex2i",
    "glVertex2s",
    "glVertex3d",
    "glVertex3f",
    "glVertex3i",
    "glVertex3s",
    "glVertex4d",
    "glVertex4f",
    "glVertex4i",
    "glVertex4s",
    "glVertex2dv",
    "glVertex2fv",
    "glVertex2iv",
    "glVertex2sv",
    "glVertex3dv",
    "glVertex3fv",
    "glVertex3iv",
    "glVertex3sv",
    "glVertex4dv",
    "glVertex4fv",
    "glVertex4iv",
    "glVertex4sv",
    "glNormal3b",
    "glNormal3d",
    "glNormal3f",
    "glNormal3i",
    "glNormal3s",
    "glNormal3bv",
    "glNormal3dv",
    "glNormal3fv",
    "glNormal3iv",
    "glNormal3sv",
    "glIndexd",
    "glIndexf",
    "glIndexi",
    "glIndexs",
    "glIndexub",
    "glIndexdv",
    "glIndexfv",
    "glIndexiv",
    "glIndexsv",
    "glIndexubv",
    "glColor3b",
    "glColor3d",
    "glColor3f",
    "glColor3i",
    "glColor3s",
    "glColor3ub",
    "glColor3ui",
    "glColor3us",
    "glColor4b",
    "glColor4d",
    "glColor4f",
    "glColor4i",
    "glColor4s",
    "glColor4ub",
    "glColor4ui",
    "glColor4us",
    "glColor3bv",
    "glColor3dv",
    "glColor3fv",
    "glColor3iv",
    "glColor3sv",
    "glColor3ubv",
    "glColor3uiv",
    "glColor3usv",
    "glColor4bv",
    "glColor4dv",
    "glColor4fv",
    "glColor4iv",
    "glColor4sv",
    "glColor4ubv",
    "glColor4uiv",
    "glColor4usv",
    "glTexCoord1d",
    "glTexCoord1f",
    "glTexCoord1i",
    "glTexCoord1s",
    "glTexCoord2d",
    "glTexCoord2f",
    "glTexCoord2i",
    "glTexCoord2s",
    "glTexCoord3d",
    "glTexCoord3f",
    "glTexCoord3i",
    "glTexCoord3s",
    "glTexCoord4d",
    "glTexCoord4f",
    "glTexCoord4i",
    "glTexCoord4s",
    "glTexCoord1dv",
    "glTexCoord1fv",
    "glTexCoord1iv",
    "glTexCoord1sv",
    "glTexCoord2dv",
    "glTexCoord2fv",
    "glTexCoord2iv",
    "glTexCoord2sv",
    "glTexCoord3dv",
    "glTexCoord3fv",
    "glTexCoord3iv",
    "glTexCoord3sv",
    "glTexCoord4dv",
    "glTexCoord4fv",
    "glTexCoord4iv",
    "glTexCoord4sv",
    "glRasterPos2d",
    "glRasterPos2f",
    "glRasterPos2i",
    "glRasterPos2s",
    "glRasterPos3d",
    "glRasterPos3f",
    "glRasterPos3i",
    "glRasterPos3s",
    "glRasterPos4d",
    "glRasterPos4f",
    "glRasterPos4i",
    "glRasterPos4s",
    "glRasterPos2dv",
    "glRasterPos2fv",
    "glRasterPos2iv",
    "glRasterPos2sv",
    "glRasterPos3dv",
    "glRasterPos3fv",
    "glRasterPos3iv",
    "glRasterPos3sv",
    "glRasterPos4dv",
    "glRasterPos4fv",
    "glRasterPos4iv",
    "glRasterPos4sv",
    "glRectd",
    "glRectf",
    "glRecti",
    "glRects",
    "glRectdv",
    "glRectfv",
    "glRectiv",
    "glRectsv",
    "glVertexPointer",
    "glNormalPointer",
    "glColorPointer",
    "glIndexPointer",
    "glTexCoordPointer",
    "glEdgeFlagPointer",
    "glGetPointerv",
    "glArrayElement",
    "glDrawArrays",
    "glDrawElements",
    "glInterleavedArrays",
    "glShadeModel",
    "glLightf",
    "glLighti",
    "glLightfv",
    "glLightiv",
    "glGetLightfv",
    "glGetLightiv",
    "glLightModelf",
    "glLightModeli",
    "glLightModelfv",
    "glLightModeliv",
    "glMaterialf",
    "glMateriali",
    "glMaterialfv",
    "glMaterialiv",
    "glGetMaterialfv",
    "glGetMaterialiv",
    "glColorMaterial",
    "glPixelZoom",
    "glPixelStoref",
    "glPixelStorei",
    "glPixelTransferf",
    "glPixelTransferi",
    "glPixelMapfv",
    "glPixelMapuiv",
    "glPixelMapusv",
    "glGetPixelMapfv",
    "glGetPixelMapuiv",
    "glGetPixelMapusv",
    "glBitmap",
    "glReadPixels",
    "glDrawPixels",
    "glCopyPixels",
    "glStencilFunc",
    "glStencilMask",
    "glStencilOp",
    "glClearStencil",
    "glTexGend",
    "glTexGenf",
    "glTexGeni",
    "glTexGendv",
    "glTexGenfv",
    "glTexGeniv",
    "glGetTexGendv",
    "glGetTexGenfv",
    "glGetTexGeniv",
    "glTexEnvf",
    "glTexEnvi",
    "glTexEnvfv",
    "glTexEnviv",
    "glGetTexEnvfv",
    "glGetTexEnviv",
    "glTexParameterf",
    "glTexParameteri",
    "glTexParameterfv",
    "glTexParameteriv",
    "glGetTexParameterfv",
    "glGetTexParameteriv",
    "glGetTexLevelParameterfv",
    "glGetTexLevelParameteriv",
    "glTexImage1D",
    "glTexImage2D",
    "glGetTexImage",
    "glGenTextures",
    "glDeleteTextures",
    "glBindTexture",
    "glPrioritizeTextures",
    "glAreTexturesResident",
    "glIsTexture",
    "glTexSubImage1D",
    "glTexSubImage2D",
    "glCopyTexImage1D",
    "glCopyTexImage2D",
    "glCopyTexSubImage1D",
    "glCopyTexSubImage2D",
    "glMap1d",
    "glMap1f",
    "glMap2d",
    "glMap2f",
    "glGetMapdv",
    "glGetMapfv",
    "glGetMapiv",
    "glEvalCoord1d",
    "glEvalCoord1f",
    "glEvalCoord1dv",
    "glEvalCoord1fv",
    "glEvalCoord2d",
    "glEvalCoord2f",
    "glEvalCoord2dv",
    "glEvalCoord2fv",
    "glMapGrid1d",
    "glMapGrid1f",
    "glMapGrid2d",
    "glMapGrid2f",
    "glEvalPoint1",
    "glEvalPoint2",
    "glEvalMesh1",
    "glEvalMesh2",
    "glFogf",
    "glFogi",
    "glFogfv",
    "glFogiv",
    "glFeedbackBuffer",
    "glPassThrough",
    "glSelectBuffer",
    "glInitNames",
    "glLoadName",
    "glPushName",
    "glPopName",
];

/// Fonctions d'OpenGL 1.1 de l'hôte.
pub struct Fns {
    pub glClearIndex: unsafe extern "C" fn(f32),
    pub glClearColor: unsafe extern "C" fn(f32, f32, f32, f32),
    pub glClear: unsafe extern "C" fn(u32),
    pub glIndexMask: unsafe extern "C" fn(u32),
    pub glColorMask: unsafe extern "C" fn(u8, u8, u8, u8),
    pub glAlphaFunc: unsafe extern "C" fn(u32, f32),
    pub glBlendFunc: unsafe extern "C" fn(u32, u32),
    pub glLogicOp: unsafe extern "C" fn(u32),
    pub glCullFace: unsafe extern "C" fn(u32),
    pub glFrontFace: unsafe extern "C" fn(u32),
    pub glPointSize: unsafe extern "C" fn(f32),
    pub glLineWidth: unsafe extern "C" fn(f32),
    pub glLineStipple: unsafe extern "C" fn(i32, u16),
    pub glPolygonMode: unsafe extern "C" fn(u32, u32),
    pub glPolygonOffset: unsafe extern "C" fn(f32, f32),
    pub glPolygonStipple: unsafe extern "C" fn(*const c_void),
    pub glGetPolygonStipple: unsafe extern "C" fn(*const c_void),
    pub glEdgeFlag: unsafe extern "C" fn(u8),
    pub glEdgeFlagv: unsafe extern "C" fn(*const c_void),
    pub glScissor: unsafe extern "C" fn(i32, i32, i32, i32),
    pub glClipPlane: unsafe extern "C" fn(u32, *const c_void),
    pub glGetClipPlane: unsafe extern "C" fn(u32, *const c_void),
    pub glDrawBuffer: unsafe extern "C" fn(u32),
    pub glReadBuffer: unsafe extern "C" fn(u32),
    pub glEnable: unsafe extern "C" fn(u32),
    pub glDisable: unsafe extern "C" fn(u32),
    pub glIsEnabled: unsafe extern "C" fn(u32) -> u8,
    pub glEnableClientState: unsafe extern "C" fn(u32),
    pub glDisableClientState: unsafe extern "C" fn(u32),
    pub glGetBooleanv: unsafe extern "C" fn(u32, *const c_void),
    pub glGetDoublev: unsafe extern "C" fn(u32, *const c_void),
    pub glGetFloatv: unsafe extern "C" fn(u32, *const c_void),
    pub glGetIntegerv: unsafe extern "C" fn(u32, *const c_void),
    pub glPushAttrib: unsafe extern "C" fn(u32),
    pub glPopAttrib: unsafe extern "C" fn(),
    pub glPushClientAttrib: unsafe extern "C" fn(u32),
    pub glPopClientAttrib: unsafe extern "C" fn(),
    pub glRenderMode: unsafe extern "C" fn(u32) -> i32,
    pub glGetError: unsafe extern "C" fn() -> u32,
    pub glGetString: unsafe extern "C" fn(u32) -> *const u8,
    pub glFinish: unsafe extern "C" fn(),
    pub glFlush: unsafe extern "C" fn(),
    pub glHint: unsafe extern "C" fn(u32, u32),
    pub glClearDepth: unsafe extern "C" fn(f64),
    pub glDepthFunc: unsafe extern "C" fn(u32),
    pub glDepthMask: unsafe extern "C" fn(u8),
    pub glDepthRange: unsafe extern "C" fn(f64, f64),
    pub glClearAccum: unsafe extern "C" fn(f32, f32, f32, f32),
    pub glAccum: unsafe extern "C" fn(u32, f32),
    pub glMatrixMode: unsafe extern "C" fn(u32),
    pub glOrtho: unsafe extern "C" fn(f64, f64, f64, f64, f64, f64),
    pub glFrustum: unsafe extern "C" fn(f64, f64, f64, f64, f64, f64),
    pub glViewport: unsafe extern "C" fn(i32, i32, i32, i32),
    pub glPushMatrix: unsafe extern "C" fn(),
    pub glPopMatrix: unsafe extern "C" fn(),
    pub glLoadIdentity: unsafe extern "C" fn(),
    pub glLoadMatrixd: unsafe extern "C" fn(*const c_void),
    pub glLoadMatrixf: unsafe extern "C" fn(*const c_void),
    pub glMultMatrixd: unsafe extern "C" fn(*const c_void),
    pub glMultMatrixf: unsafe extern "C" fn(*const c_void),
    pub glRotated: unsafe extern "C" fn(f64, f64, f64, f64),
    pub glRotatef: unsafe extern "C" fn(f32, f32, f32, f32),
    pub glScaled: unsafe extern "C" fn(f64, f64, f64),
    pub glScalef: unsafe extern "C" fn(f32, f32, f32),
    pub glTranslated: unsafe extern "C" fn(f64, f64, f64),
    pub glTranslatef: unsafe extern "C" fn(f32, f32, f32),
    pub glIsList: unsafe extern "C" fn(u32) -> u8,
    pub glDeleteLists: unsafe extern "C" fn(u32, i32),
    pub glGenLists: unsafe extern "C" fn(i32) -> u32,
    pub glNewList: unsafe extern "C" fn(u32, u32),
    pub glEndList: unsafe extern "C" fn(),
    pub glCallList: unsafe extern "C" fn(u32),
    pub glCallLists: unsafe extern "C" fn(i32, u32, *const c_void),
    pub glListBase: unsafe extern "C" fn(u32),
    pub glBegin: unsafe extern "C" fn(u32),
    pub glEnd: unsafe extern "C" fn(),
    pub glVertex2d: unsafe extern "C" fn(f64, f64),
    pub glVertex2f: unsafe extern "C" fn(f32, f32),
    pub glVertex2i: unsafe extern "C" fn(i32, i32),
    pub glVertex2s: unsafe extern "C" fn(i16, i16),
    pub glVertex3d: unsafe extern "C" fn(f64, f64, f64),
    pub glVertex3f: unsafe extern "C" fn(f32, f32, f32),
    pub glVertex3i: unsafe extern "C" fn(i32, i32, i32),
    pub glVertex3s: unsafe extern "C" fn(i16, i16, i16),
    pub glVertex4d: unsafe extern "C" fn(f64, f64, f64, f64),
    pub glVertex4f: unsafe extern "C" fn(f32, f32, f32, f32),
    pub glVertex4i: unsafe extern "C" fn(i32, i32, i32, i32),
    pub glVertex4s: unsafe extern "C" fn(i16, i16, i16, i16),
    pub glVertex2dv: unsafe extern "C" fn(*const c_void),
    pub glVertex2fv: unsafe extern "C" fn(*const c_void),
    pub glVertex2iv: unsafe extern "C" fn(*const c_void),
    pub glVertex2sv: unsafe extern "C" fn(*const c_void),
    pub glVertex3dv: unsafe extern "C" fn(*const c_void),
    pub glVertex3fv: unsafe extern "C" fn(*const c_void),
    pub glVertex3iv: unsafe extern "C" fn(*const c_void),
    pub glVertex3sv: unsafe extern "C" fn(*const c_void),
    pub glVertex4dv: unsafe extern "C" fn(*const c_void),
    pub glVertex4fv: unsafe extern "C" fn(*const c_void),
    pub glVertex4iv: unsafe extern "C" fn(*const c_void),
    pub glVertex4sv: unsafe extern "C" fn(*const c_void),
    pub glNormal3b: unsafe extern "C" fn(i8, i8, i8),
    pub glNormal3d: unsafe extern "C" fn(f64, f64, f64),
    pub glNormal3f: unsafe extern "C" fn(f32, f32, f32),
    pub glNormal3i: unsafe extern "C" fn(i32, i32, i32),
    pub glNormal3s: unsafe extern "C" fn(i16, i16, i16),
    pub glNormal3bv: unsafe extern "C" fn(*const c_void),
    pub glNormal3dv: unsafe extern "C" fn(*const c_void),
    pub glNormal3fv: unsafe extern "C" fn(*const c_void),
    pub glNormal3iv: unsafe extern "C" fn(*const c_void),
    pub glNormal3sv: unsafe extern "C" fn(*const c_void),
    pub glIndexd: unsafe extern "C" fn(f64),
    pub glIndexf: unsafe extern "C" fn(f32),
    pub glIndexi: unsafe extern "C" fn(i32),
    pub glIndexs: unsafe extern "C" fn(i16),
    pub glIndexub: unsafe extern "C" fn(u8),
    pub glIndexdv: unsafe extern "C" fn(*const c_void),
    pub glIndexfv: unsafe extern "C" fn(*const c_void),
    pub glIndexiv: unsafe extern "C" fn(*const c_void),
    pub glIndexsv: unsafe extern "C" fn(*const c_void),
    pub glIndexubv: unsafe extern "C" fn(*const c_void),
    pub glColor3b: unsafe extern "C" fn(i8, i8, i8),
    pub glColor3d: unsafe extern "C" fn(f64, f64, f64),
    pub glColor3f: unsafe extern "C" fn(f32, f32, f32),
    pub glColor3i: unsafe extern "C" fn(i32, i32, i32),
    pub glColor3s: unsafe extern "C" fn(i16, i16, i16),
    pub glColor3ub: unsafe extern "C" fn(u8, u8, u8),
    pub glColor3ui: unsafe extern "C" fn(u32, u32, u32),
    pub glColor3us: unsafe extern "C" fn(u16, u16, u16),
    pub glColor4b: unsafe extern "C" fn(i8, i8, i8, i8),
    pub glColor4d: unsafe extern "C" fn(f64, f64, f64, f64),
    pub glColor4f: unsafe extern "C" fn(f32, f32, f32, f32),
    pub glColor4i: unsafe extern "C" fn(i32, i32, i32, i32),
    pub glColor4s: unsafe extern "C" fn(i16, i16, i16, i16),
    pub glColor4ub: unsafe extern "C" fn(u8, u8, u8, u8),
    pub glColor4ui: unsafe extern "C" fn(u32, u32, u32, u32),
    pub glColor4us: unsafe extern "C" fn(u16, u16, u16, u16),
    pub glColor3bv: unsafe extern "C" fn(*const c_void),
    pub glColor3dv: unsafe extern "C" fn(*const c_void),
    pub glColor3fv: unsafe extern "C" fn(*const c_void),
    pub glColor3iv: unsafe extern "C" fn(*const c_void),
    pub glColor3sv: unsafe extern "C" fn(*const c_void),
    pub glColor3ubv: unsafe extern "C" fn(*const c_void),
    pub glColor3uiv: unsafe extern "C" fn(*const c_void),
    pub glColor3usv: unsafe extern "C" fn(*const c_void),
    pub glColor4bv: unsafe extern "C" fn(*const c_void),
    pub glColor4dv: unsafe extern "C" fn(*const c_void),
    pub glColor4fv: unsafe extern "C" fn(*const c_void),
    pub glColor4iv: unsafe extern "C" fn(*const c_void),
    pub glColor4sv: unsafe extern "C" fn(*const c_void),
    pub glColor4ubv: unsafe extern "C" fn(*const c_void),
    pub glColor4uiv: unsafe extern "C" fn(*const c_void),
    pub glColor4usv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord1d: unsafe extern "C" fn(f64),
    pub glTexCoord1f: unsafe extern "C" fn(f32),
    pub glTexCoord1i: unsafe extern "C" fn(i32),
    pub glTexCoord1s: unsafe extern "C" fn(i16),
    pub glTexCoord2d: unsafe extern "C" fn(f64, f64),
    pub glTexCoord2f: unsafe extern "C" fn(f32, f32),
    pub glTexCoord2i: unsafe extern "C" fn(i32, i32),
    pub glTexCoord2s: unsafe extern "C" fn(i16, i16),
    pub glTexCoord3d: unsafe extern "C" fn(f64, f64, f64),
    pub glTexCoord3f: unsafe extern "C" fn(f32, f32, f32),
    pub glTexCoord3i: unsafe extern "C" fn(i32, i32, i32),
    pub glTexCoord3s: unsafe extern "C" fn(i16, i16, i16),
    pub glTexCoord4d: unsafe extern "C" fn(f64, f64, f64, f64),
    pub glTexCoord4f: unsafe extern "C" fn(f32, f32, f32, f32),
    pub glTexCoord4i: unsafe extern "C" fn(i32, i32, i32, i32),
    pub glTexCoord4s: unsafe extern "C" fn(i16, i16, i16, i16),
    pub glTexCoord1dv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord1fv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord1iv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord1sv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord2dv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord2fv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord2iv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord2sv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord3dv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord3fv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord3iv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord3sv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord4dv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord4fv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord4iv: unsafe extern "C" fn(*const c_void),
    pub glTexCoord4sv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos2d: unsafe extern "C" fn(f64, f64),
    pub glRasterPos2f: unsafe extern "C" fn(f32, f32),
    pub glRasterPos2i: unsafe extern "C" fn(i32, i32),
    pub glRasterPos2s: unsafe extern "C" fn(i16, i16),
    pub glRasterPos3d: unsafe extern "C" fn(f64, f64, f64),
    pub glRasterPos3f: unsafe extern "C" fn(f32, f32, f32),
    pub glRasterPos3i: unsafe extern "C" fn(i32, i32, i32),
    pub glRasterPos3s: unsafe extern "C" fn(i16, i16, i16),
    pub glRasterPos4d: unsafe extern "C" fn(f64, f64, f64, f64),
    pub glRasterPos4f: unsafe extern "C" fn(f32, f32, f32, f32),
    pub glRasterPos4i: unsafe extern "C" fn(i32, i32, i32, i32),
    pub glRasterPos4s: unsafe extern "C" fn(i16, i16, i16, i16),
    pub glRasterPos2dv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos2fv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos2iv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos2sv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos3dv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos3fv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos3iv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos3sv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos4dv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos4fv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos4iv: unsafe extern "C" fn(*const c_void),
    pub glRasterPos4sv: unsafe extern "C" fn(*const c_void),
    pub glRectd: unsafe extern "C" fn(f64, f64, f64, f64),
    pub glRectf: unsafe extern "C" fn(f32, f32, f32, f32),
    pub glRecti: unsafe extern "C" fn(i32, i32, i32, i32),
    pub glRects: unsafe extern "C" fn(i16, i16, i16, i16),
    pub glRectdv: unsafe extern "C" fn(*const c_void, *const c_void),
    pub glRectfv: unsafe extern "C" fn(*const c_void, *const c_void),
    pub glRectiv: unsafe extern "C" fn(*const c_void, *const c_void),
    pub glRectsv: unsafe extern "C" fn(*const c_void, *const c_void),
    pub glVertexPointer: unsafe extern "C" fn(i32, u32, i32, *const c_void),
    pub glNormalPointer: unsafe extern "C" fn(u32, i32, *const c_void),
    pub glColorPointer: unsafe extern "C" fn(i32, u32, i32, *const c_void),
    pub glIndexPointer: unsafe extern "C" fn(u32, i32, *const c_void),
    pub glTexCoordPointer: unsafe extern "C" fn(i32, u32, i32, *const c_void),
    pub glEdgeFlagPointer: unsafe extern "C" fn(i32, *const c_void),
    pub glGetPointerv: unsafe extern "C" fn(u32, *const c_void),
    pub glArrayElement: unsafe extern "C" fn(i32),
    pub glDrawArrays: unsafe extern "C" fn(u32, i32, i32),
    pub glDrawElements: unsafe extern "C" fn(u32, i32, u32, *const c_void),
    pub glInterleavedArrays: unsafe extern "C" fn(u32, i32, *const c_void),
    pub glShadeModel: unsafe extern "C" fn(u32),
    pub glLightf: unsafe extern "C" fn(u32, u32, f32),
    pub glLighti: unsafe extern "C" fn(u32, u32, i32),
    pub glLightfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glLightiv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetLightfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetLightiv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glLightModelf: unsafe extern "C" fn(u32, f32),
    pub glLightModeli: unsafe extern "C" fn(u32, i32),
    pub glLightModelfv: unsafe extern "C" fn(u32, *const c_void),
    pub glLightModeliv: unsafe extern "C" fn(u32, *const c_void),
    pub glMaterialf: unsafe extern "C" fn(u32, u32, f32),
    pub glMateriali: unsafe extern "C" fn(u32, u32, i32),
    pub glMaterialfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glMaterialiv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetMaterialfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetMaterialiv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glColorMaterial: unsafe extern "C" fn(u32, u32),
    pub glPixelZoom: unsafe extern "C" fn(f32, f32),
    pub glPixelStoref: unsafe extern "C" fn(u32, f32),
    pub glPixelStorei: unsafe extern "C" fn(u32, i32),
    pub glPixelTransferf: unsafe extern "C" fn(u32, f32),
    pub glPixelTransferi: unsafe extern "C" fn(u32, i32),
    pub glPixelMapfv: unsafe extern "C" fn(u32, i32, *const c_void),
    pub glPixelMapuiv: unsafe extern "C" fn(u32, i32, *const c_void),
    pub glPixelMapusv: unsafe extern "C" fn(u32, i32, *const c_void),
    pub glGetPixelMapfv: unsafe extern "C" fn(u32, *const c_void),
    pub glGetPixelMapuiv: unsafe extern "C" fn(u32, *const c_void),
    pub glGetPixelMapusv: unsafe extern "C" fn(u32, *const c_void),
    pub glBitmap: unsafe extern "C" fn(i32, i32, f32, f32, f32, f32, *const c_void),
    pub glReadPixels: unsafe extern "C" fn(i32, i32, i32, i32, u32, u32, *const c_void),
    pub glDrawPixels: unsafe extern "C" fn(i32, i32, u32, u32, *const c_void),
    pub glCopyPixels: unsafe extern "C" fn(i32, i32, i32, i32, u32),
    pub glStencilFunc: unsafe extern "C" fn(u32, i32, u32),
    pub glStencilMask: unsafe extern "C" fn(u32),
    pub glStencilOp: unsafe extern "C" fn(u32, u32, u32),
    pub glClearStencil: unsafe extern "C" fn(i32),
    pub glTexGend: unsafe extern "C" fn(u32, u32, f64),
    pub glTexGenf: unsafe extern "C" fn(u32, u32, f32),
    pub glTexGeni: unsafe extern "C" fn(u32, u32, i32),
    pub glTexGendv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glTexGenfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glTexGeniv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetTexGendv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetTexGenfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetTexGeniv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glTexEnvf: unsafe extern "C" fn(u32, u32, f32),
    pub glTexEnvi: unsafe extern "C" fn(u32, u32, i32),
    pub glTexEnvfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glTexEnviv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetTexEnvfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetTexEnviv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glTexParameterf: unsafe extern "C" fn(u32, u32, f32),
    pub glTexParameteri: unsafe extern "C" fn(u32, u32, i32),
    pub glTexParameterfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glTexParameteriv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetTexParameterfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetTexParameteriv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetTexLevelParameterfv: unsafe extern "C" fn(u32, i32, u32, *const c_void),
    pub glGetTexLevelParameteriv: unsafe extern "C" fn(u32, i32, u32, *const c_void),
    pub glTexImage1D: unsafe extern "C" fn(u32, i32, i32, i32, i32, u32, u32, *const c_void),
    pub glTexImage2D: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void),
    pub glGetTexImage: unsafe extern "C" fn(u32, i32, u32, u32, *const c_void),
    pub glGenTextures: unsafe extern "C" fn(i32, *const c_void),
    pub glDeleteTextures: unsafe extern "C" fn(i32, *const c_void),
    pub glBindTexture: unsafe extern "C" fn(u32, u32),
    pub glPrioritizeTextures: unsafe extern "C" fn(i32, *const c_void, *const c_void),
    pub glAreTexturesResident: unsafe extern "C" fn(i32, *const c_void, *const c_void) -> u8,
    pub glIsTexture: unsafe extern "C" fn(u32) -> u8,
    pub glTexSubImage1D: unsafe extern "C" fn(u32, i32, i32, i32, u32, u32, *const c_void),
    pub glTexSubImage2D: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void),
    pub glCopyTexImage1D: unsafe extern "C" fn(u32, i32, u32, i32, i32, i32, i32),
    pub glCopyTexImage2D: unsafe extern "C" fn(u32, i32, u32, i32, i32, i32, i32, i32),
    pub glCopyTexSubImage1D: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32),
    pub glCopyTexSubImage2D: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, i32, i32),
    pub glMap1d: unsafe extern "C" fn(u32, f64, f64, i32, i32, *const c_void),
    pub glMap1f: unsafe extern "C" fn(u32, f32, f32, i32, i32, *const c_void),
    pub glMap2d: unsafe extern "C" fn(u32, f64, f64, i32, i32, f64, f64, i32, i32, *const c_void),
    pub glMap2f: unsafe extern "C" fn(u32, f32, f32, i32, i32, f32, f32, i32, i32, *const c_void),
    pub glGetMapdv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetMapfv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glGetMapiv: unsafe extern "C" fn(u32, u32, *const c_void),
    pub glEvalCoord1d: unsafe extern "C" fn(f64),
    pub glEvalCoord1f: unsafe extern "C" fn(f32),
    pub glEvalCoord1dv: unsafe extern "C" fn(*const c_void),
    pub glEvalCoord1fv: unsafe extern "C" fn(*const c_void),
    pub glEvalCoord2d: unsafe extern "C" fn(f64, f64),
    pub glEvalCoord2f: unsafe extern "C" fn(f32, f32),
    pub glEvalCoord2dv: unsafe extern "C" fn(*const c_void),
    pub glEvalCoord2fv: unsafe extern "C" fn(*const c_void),
    pub glMapGrid1d: unsafe extern "C" fn(i32, f64, f64),
    pub glMapGrid1f: unsafe extern "C" fn(i32, f32, f32),
    pub glMapGrid2d: unsafe extern "C" fn(i32, f64, f64, i32, f64, f64),
    pub glMapGrid2f: unsafe extern "C" fn(i32, f32, f32, i32, f32, f32),
    pub glEvalPoint1: unsafe extern "C" fn(i32),
    pub glEvalPoint2: unsafe extern "C" fn(i32, i32),
    pub glEvalMesh1: unsafe extern "C" fn(u32, i32, i32),
    pub glEvalMesh2: unsafe extern "C" fn(u32, i32, i32, i32, i32),
    pub glFogf: unsafe extern "C" fn(u32, f32),
    pub glFogi: unsafe extern "C" fn(u32, i32),
    pub glFogfv: unsafe extern "C" fn(u32, *const c_void),
    pub glFogiv: unsafe extern "C" fn(u32, *const c_void),
    pub glFeedbackBuffer: unsafe extern "C" fn(i32, u32, *const c_void),
    pub glPassThrough: unsafe extern "C" fn(f32),
    pub glSelectBuffer: unsafe extern "C" fn(i32, *const c_void),
    pub glInitNames: unsafe extern "C" fn(),
    pub glLoadName: unsafe extern "C" fn(u32),
    pub glPushName: unsafe extern "C" fn(u32),
    pub glPopName: unsafe extern "C" fn(),
}

impl Fns {
    /// Charge toutes les fonctions ; échoue si l'une manque.
    pub fn load(get: &dyn Fn(&str) -> *const c_void) -> Result<Self, String> {
        let f = |n: &str| { let p = get(n); if p.is_null() { Err(format!("OpenGL: {n} missing")) } else { Ok(p) } };
        // SAFETY: pointeurs rendus par le chargeur d'OpenGL pour ces noms,
        // de signatures conformes à gl.h.
        unsafe {
            Ok(Self {
                glClearIndex: std::mem::transmute::<*const c_void, _>(f("glClearIndex")?),
                glClearColor: std::mem::transmute::<*const c_void, _>(f("glClearColor")?),
                glClear: std::mem::transmute::<*const c_void, _>(f("glClear")?),
                glIndexMask: std::mem::transmute::<*const c_void, _>(f("glIndexMask")?),
                glColorMask: std::mem::transmute::<*const c_void, _>(f("glColorMask")?),
                glAlphaFunc: std::mem::transmute::<*const c_void, _>(f("glAlphaFunc")?),
                glBlendFunc: std::mem::transmute::<*const c_void, _>(f("glBlendFunc")?),
                glLogicOp: std::mem::transmute::<*const c_void, _>(f("glLogicOp")?),
                glCullFace: std::mem::transmute::<*const c_void, _>(f("glCullFace")?),
                glFrontFace: std::mem::transmute::<*const c_void, _>(f("glFrontFace")?),
                glPointSize: std::mem::transmute::<*const c_void, _>(f("glPointSize")?),
                glLineWidth: std::mem::transmute::<*const c_void, _>(f("glLineWidth")?),
                glLineStipple: std::mem::transmute::<*const c_void, _>(f("glLineStipple")?),
                glPolygonMode: std::mem::transmute::<*const c_void, _>(f("glPolygonMode")?),
                glPolygonOffset: std::mem::transmute::<*const c_void, _>(f("glPolygonOffset")?),
                glPolygonStipple: std::mem::transmute::<*const c_void, _>(f("glPolygonStipple")?),
                glGetPolygonStipple: std::mem::transmute::<*const c_void, _>(f("glGetPolygonStipple")?),
                glEdgeFlag: std::mem::transmute::<*const c_void, _>(f("glEdgeFlag")?),
                glEdgeFlagv: std::mem::transmute::<*const c_void, _>(f("glEdgeFlagv")?),
                glScissor: std::mem::transmute::<*const c_void, _>(f("glScissor")?),
                glClipPlane: std::mem::transmute::<*const c_void, _>(f("glClipPlane")?),
                glGetClipPlane: std::mem::transmute::<*const c_void, _>(f("glGetClipPlane")?),
                glDrawBuffer: std::mem::transmute::<*const c_void, _>(f("glDrawBuffer")?),
                glReadBuffer: std::mem::transmute::<*const c_void, _>(f("glReadBuffer")?),
                glEnable: std::mem::transmute::<*const c_void, _>(f("glEnable")?),
                glDisable: std::mem::transmute::<*const c_void, _>(f("glDisable")?),
                glIsEnabled: std::mem::transmute::<*const c_void, _>(f("glIsEnabled")?),
                glEnableClientState: std::mem::transmute::<*const c_void, _>(f("glEnableClientState")?),
                glDisableClientState: std::mem::transmute::<*const c_void, _>(f("glDisableClientState")?),
                glGetBooleanv: std::mem::transmute::<*const c_void, _>(f("glGetBooleanv")?),
                glGetDoublev: std::mem::transmute::<*const c_void, _>(f("glGetDoublev")?),
                glGetFloatv: std::mem::transmute::<*const c_void, _>(f("glGetFloatv")?),
                glGetIntegerv: std::mem::transmute::<*const c_void, _>(f("glGetIntegerv")?),
                glPushAttrib: std::mem::transmute::<*const c_void, _>(f("glPushAttrib")?),
                glPopAttrib: std::mem::transmute::<*const c_void, _>(f("glPopAttrib")?),
                glPushClientAttrib: std::mem::transmute::<*const c_void, _>(f("glPushClientAttrib")?),
                glPopClientAttrib: std::mem::transmute::<*const c_void, _>(f("glPopClientAttrib")?),
                glRenderMode: std::mem::transmute::<*const c_void, _>(f("glRenderMode")?),
                glGetError: std::mem::transmute::<*const c_void, _>(f("glGetError")?),
                glGetString: std::mem::transmute::<*const c_void, _>(f("glGetString")?),
                glFinish: std::mem::transmute::<*const c_void, _>(f("glFinish")?),
                glFlush: std::mem::transmute::<*const c_void, _>(f("glFlush")?),
                glHint: std::mem::transmute::<*const c_void, _>(f("glHint")?),
                glClearDepth: std::mem::transmute::<*const c_void, _>(f("glClearDepth")?),
                glDepthFunc: std::mem::transmute::<*const c_void, _>(f("glDepthFunc")?),
                glDepthMask: std::mem::transmute::<*const c_void, _>(f("glDepthMask")?),
                glDepthRange: std::mem::transmute::<*const c_void, _>(f("glDepthRange")?),
                glClearAccum: std::mem::transmute::<*const c_void, _>(f("glClearAccum")?),
                glAccum: std::mem::transmute::<*const c_void, _>(f("glAccum")?),
                glMatrixMode: std::mem::transmute::<*const c_void, _>(f("glMatrixMode")?),
                glOrtho: std::mem::transmute::<*const c_void, _>(f("glOrtho")?),
                glFrustum: std::mem::transmute::<*const c_void, _>(f("glFrustum")?),
                glViewport: std::mem::transmute::<*const c_void, _>(f("glViewport")?),
                glPushMatrix: std::mem::transmute::<*const c_void, _>(f("glPushMatrix")?),
                glPopMatrix: std::mem::transmute::<*const c_void, _>(f("glPopMatrix")?),
                glLoadIdentity: std::mem::transmute::<*const c_void, _>(f("glLoadIdentity")?),
                glLoadMatrixd: std::mem::transmute::<*const c_void, _>(f("glLoadMatrixd")?),
                glLoadMatrixf: std::mem::transmute::<*const c_void, _>(f("glLoadMatrixf")?),
                glMultMatrixd: std::mem::transmute::<*const c_void, _>(f("glMultMatrixd")?),
                glMultMatrixf: std::mem::transmute::<*const c_void, _>(f("glMultMatrixf")?),
                glRotated: std::mem::transmute::<*const c_void, _>(f("glRotated")?),
                glRotatef: std::mem::transmute::<*const c_void, _>(f("glRotatef")?),
                glScaled: std::mem::transmute::<*const c_void, _>(f("glScaled")?),
                glScalef: std::mem::transmute::<*const c_void, _>(f("glScalef")?),
                glTranslated: std::mem::transmute::<*const c_void, _>(f("glTranslated")?),
                glTranslatef: std::mem::transmute::<*const c_void, _>(f("glTranslatef")?),
                glIsList: std::mem::transmute::<*const c_void, _>(f("glIsList")?),
                glDeleteLists: std::mem::transmute::<*const c_void, _>(f("glDeleteLists")?),
                glGenLists: std::mem::transmute::<*const c_void, _>(f("glGenLists")?),
                glNewList: std::mem::transmute::<*const c_void, _>(f("glNewList")?),
                glEndList: std::mem::transmute::<*const c_void, _>(f("glEndList")?),
                glCallList: std::mem::transmute::<*const c_void, _>(f("glCallList")?),
                glCallLists: std::mem::transmute::<*const c_void, _>(f("glCallLists")?),
                glListBase: std::mem::transmute::<*const c_void, _>(f("glListBase")?),
                glBegin: std::mem::transmute::<*const c_void, _>(f("glBegin")?),
                glEnd: std::mem::transmute::<*const c_void, _>(f("glEnd")?),
                glVertex2d: std::mem::transmute::<*const c_void, _>(f("glVertex2d")?),
                glVertex2f: std::mem::transmute::<*const c_void, _>(f("glVertex2f")?),
                glVertex2i: std::mem::transmute::<*const c_void, _>(f("glVertex2i")?),
                glVertex2s: std::mem::transmute::<*const c_void, _>(f("glVertex2s")?),
                glVertex3d: std::mem::transmute::<*const c_void, _>(f("glVertex3d")?),
                glVertex3f: std::mem::transmute::<*const c_void, _>(f("glVertex3f")?),
                glVertex3i: std::mem::transmute::<*const c_void, _>(f("glVertex3i")?),
                glVertex3s: std::mem::transmute::<*const c_void, _>(f("glVertex3s")?),
                glVertex4d: std::mem::transmute::<*const c_void, _>(f("glVertex4d")?),
                glVertex4f: std::mem::transmute::<*const c_void, _>(f("glVertex4f")?),
                glVertex4i: std::mem::transmute::<*const c_void, _>(f("glVertex4i")?),
                glVertex4s: std::mem::transmute::<*const c_void, _>(f("glVertex4s")?),
                glVertex2dv: std::mem::transmute::<*const c_void, _>(f("glVertex2dv")?),
                glVertex2fv: std::mem::transmute::<*const c_void, _>(f("glVertex2fv")?),
                glVertex2iv: std::mem::transmute::<*const c_void, _>(f("glVertex2iv")?),
                glVertex2sv: std::mem::transmute::<*const c_void, _>(f("glVertex2sv")?),
                glVertex3dv: std::mem::transmute::<*const c_void, _>(f("glVertex3dv")?),
                glVertex3fv: std::mem::transmute::<*const c_void, _>(f("glVertex3fv")?),
                glVertex3iv: std::mem::transmute::<*const c_void, _>(f("glVertex3iv")?),
                glVertex3sv: std::mem::transmute::<*const c_void, _>(f("glVertex3sv")?),
                glVertex4dv: std::mem::transmute::<*const c_void, _>(f("glVertex4dv")?),
                glVertex4fv: std::mem::transmute::<*const c_void, _>(f("glVertex4fv")?),
                glVertex4iv: std::mem::transmute::<*const c_void, _>(f("glVertex4iv")?),
                glVertex4sv: std::mem::transmute::<*const c_void, _>(f("glVertex4sv")?),
                glNormal3b: std::mem::transmute::<*const c_void, _>(f("glNormal3b")?),
                glNormal3d: std::mem::transmute::<*const c_void, _>(f("glNormal3d")?),
                glNormal3f: std::mem::transmute::<*const c_void, _>(f("glNormal3f")?),
                glNormal3i: std::mem::transmute::<*const c_void, _>(f("glNormal3i")?),
                glNormal3s: std::mem::transmute::<*const c_void, _>(f("glNormal3s")?),
                glNormal3bv: std::mem::transmute::<*const c_void, _>(f("glNormal3bv")?),
                glNormal3dv: std::mem::transmute::<*const c_void, _>(f("glNormal3dv")?),
                glNormal3fv: std::mem::transmute::<*const c_void, _>(f("glNormal3fv")?),
                glNormal3iv: std::mem::transmute::<*const c_void, _>(f("glNormal3iv")?),
                glNormal3sv: std::mem::transmute::<*const c_void, _>(f("glNormal3sv")?),
                glIndexd: std::mem::transmute::<*const c_void, _>(f("glIndexd")?),
                glIndexf: std::mem::transmute::<*const c_void, _>(f("glIndexf")?),
                glIndexi: std::mem::transmute::<*const c_void, _>(f("glIndexi")?),
                glIndexs: std::mem::transmute::<*const c_void, _>(f("glIndexs")?),
                glIndexub: std::mem::transmute::<*const c_void, _>(f("glIndexub")?),
                glIndexdv: std::mem::transmute::<*const c_void, _>(f("glIndexdv")?),
                glIndexfv: std::mem::transmute::<*const c_void, _>(f("glIndexfv")?),
                glIndexiv: std::mem::transmute::<*const c_void, _>(f("glIndexiv")?),
                glIndexsv: std::mem::transmute::<*const c_void, _>(f("glIndexsv")?),
                glIndexubv: std::mem::transmute::<*const c_void, _>(f("glIndexubv")?),
                glColor3b: std::mem::transmute::<*const c_void, _>(f("glColor3b")?),
                glColor3d: std::mem::transmute::<*const c_void, _>(f("glColor3d")?),
                glColor3f: std::mem::transmute::<*const c_void, _>(f("glColor3f")?),
                glColor3i: std::mem::transmute::<*const c_void, _>(f("glColor3i")?),
                glColor3s: std::mem::transmute::<*const c_void, _>(f("glColor3s")?),
                glColor3ub: std::mem::transmute::<*const c_void, _>(f("glColor3ub")?),
                glColor3ui: std::mem::transmute::<*const c_void, _>(f("glColor3ui")?),
                glColor3us: std::mem::transmute::<*const c_void, _>(f("glColor3us")?),
                glColor4b: std::mem::transmute::<*const c_void, _>(f("glColor4b")?),
                glColor4d: std::mem::transmute::<*const c_void, _>(f("glColor4d")?),
                glColor4f: std::mem::transmute::<*const c_void, _>(f("glColor4f")?),
                glColor4i: std::mem::transmute::<*const c_void, _>(f("glColor4i")?),
                glColor4s: std::mem::transmute::<*const c_void, _>(f("glColor4s")?),
                glColor4ub: std::mem::transmute::<*const c_void, _>(f("glColor4ub")?),
                glColor4ui: std::mem::transmute::<*const c_void, _>(f("glColor4ui")?),
                glColor4us: std::mem::transmute::<*const c_void, _>(f("glColor4us")?),
                glColor3bv: std::mem::transmute::<*const c_void, _>(f("glColor3bv")?),
                glColor3dv: std::mem::transmute::<*const c_void, _>(f("glColor3dv")?),
                glColor3fv: std::mem::transmute::<*const c_void, _>(f("glColor3fv")?),
                glColor3iv: std::mem::transmute::<*const c_void, _>(f("glColor3iv")?),
                glColor3sv: std::mem::transmute::<*const c_void, _>(f("glColor3sv")?),
                glColor3ubv: std::mem::transmute::<*const c_void, _>(f("glColor3ubv")?),
                glColor3uiv: std::mem::transmute::<*const c_void, _>(f("glColor3uiv")?),
                glColor3usv: std::mem::transmute::<*const c_void, _>(f("glColor3usv")?),
                glColor4bv: std::mem::transmute::<*const c_void, _>(f("glColor4bv")?),
                glColor4dv: std::mem::transmute::<*const c_void, _>(f("glColor4dv")?),
                glColor4fv: std::mem::transmute::<*const c_void, _>(f("glColor4fv")?),
                glColor4iv: std::mem::transmute::<*const c_void, _>(f("glColor4iv")?),
                glColor4sv: std::mem::transmute::<*const c_void, _>(f("glColor4sv")?),
                glColor4ubv: std::mem::transmute::<*const c_void, _>(f("glColor4ubv")?),
                glColor4uiv: std::mem::transmute::<*const c_void, _>(f("glColor4uiv")?),
                glColor4usv: std::mem::transmute::<*const c_void, _>(f("glColor4usv")?),
                glTexCoord1d: std::mem::transmute::<*const c_void, _>(f("glTexCoord1d")?),
                glTexCoord1f: std::mem::transmute::<*const c_void, _>(f("glTexCoord1f")?),
                glTexCoord1i: std::mem::transmute::<*const c_void, _>(f("glTexCoord1i")?),
                glTexCoord1s: std::mem::transmute::<*const c_void, _>(f("glTexCoord1s")?),
                glTexCoord2d: std::mem::transmute::<*const c_void, _>(f("glTexCoord2d")?),
                glTexCoord2f: std::mem::transmute::<*const c_void, _>(f("glTexCoord2f")?),
                glTexCoord2i: std::mem::transmute::<*const c_void, _>(f("glTexCoord2i")?),
                glTexCoord2s: std::mem::transmute::<*const c_void, _>(f("glTexCoord2s")?),
                glTexCoord3d: std::mem::transmute::<*const c_void, _>(f("glTexCoord3d")?),
                glTexCoord3f: std::mem::transmute::<*const c_void, _>(f("glTexCoord3f")?),
                glTexCoord3i: std::mem::transmute::<*const c_void, _>(f("glTexCoord3i")?),
                glTexCoord3s: std::mem::transmute::<*const c_void, _>(f("glTexCoord3s")?),
                glTexCoord4d: std::mem::transmute::<*const c_void, _>(f("glTexCoord4d")?),
                glTexCoord4f: std::mem::transmute::<*const c_void, _>(f("glTexCoord4f")?),
                glTexCoord4i: std::mem::transmute::<*const c_void, _>(f("glTexCoord4i")?),
                glTexCoord4s: std::mem::transmute::<*const c_void, _>(f("glTexCoord4s")?),
                glTexCoord1dv: std::mem::transmute::<*const c_void, _>(f("glTexCoord1dv")?),
                glTexCoord1fv: std::mem::transmute::<*const c_void, _>(f("glTexCoord1fv")?),
                glTexCoord1iv: std::mem::transmute::<*const c_void, _>(f("glTexCoord1iv")?),
                glTexCoord1sv: std::mem::transmute::<*const c_void, _>(f("glTexCoord1sv")?),
                glTexCoord2dv: std::mem::transmute::<*const c_void, _>(f("glTexCoord2dv")?),
                glTexCoord2fv: std::mem::transmute::<*const c_void, _>(f("glTexCoord2fv")?),
                glTexCoord2iv: std::mem::transmute::<*const c_void, _>(f("glTexCoord2iv")?),
                glTexCoord2sv: std::mem::transmute::<*const c_void, _>(f("glTexCoord2sv")?),
                glTexCoord3dv: std::mem::transmute::<*const c_void, _>(f("glTexCoord3dv")?),
                glTexCoord3fv: std::mem::transmute::<*const c_void, _>(f("glTexCoord3fv")?),
                glTexCoord3iv: std::mem::transmute::<*const c_void, _>(f("glTexCoord3iv")?),
                glTexCoord3sv: std::mem::transmute::<*const c_void, _>(f("glTexCoord3sv")?),
                glTexCoord4dv: std::mem::transmute::<*const c_void, _>(f("glTexCoord4dv")?),
                glTexCoord4fv: std::mem::transmute::<*const c_void, _>(f("glTexCoord4fv")?),
                glTexCoord4iv: std::mem::transmute::<*const c_void, _>(f("glTexCoord4iv")?),
                glTexCoord4sv: std::mem::transmute::<*const c_void, _>(f("glTexCoord4sv")?),
                glRasterPos2d: std::mem::transmute::<*const c_void, _>(f("glRasterPos2d")?),
                glRasterPos2f: std::mem::transmute::<*const c_void, _>(f("glRasterPos2f")?),
                glRasterPos2i: std::mem::transmute::<*const c_void, _>(f("glRasterPos2i")?),
                glRasterPos2s: std::mem::transmute::<*const c_void, _>(f("glRasterPos2s")?),
                glRasterPos3d: std::mem::transmute::<*const c_void, _>(f("glRasterPos3d")?),
                glRasterPos3f: std::mem::transmute::<*const c_void, _>(f("glRasterPos3f")?),
                glRasterPos3i: std::mem::transmute::<*const c_void, _>(f("glRasterPos3i")?),
                glRasterPos3s: std::mem::transmute::<*const c_void, _>(f("glRasterPos3s")?),
                glRasterPos4d: std::mem::transmute::<*const c_void, _>(f("glRasterPos4d")?),
                glRasterPos4f: std::mem::transmute::<*const c_void, _>(f("glRasterPos4f")?),
                glRasterPos4i: std::mem::transmute::<*const c_void, _>(f("glRasterPos4i")?),
                glRasterPos4s: std::mem::transmute::<*const c_void, _>(f("glRasterPos4s")?),
                glRasterPos2dv: std::mem::transmute::<*const c_void, _>(f("glRasterPos2dv")?),
                glRasterPos2fv: std::mem::transmute::<*const c_void, _>(f("glRasterPos2fv")?),
                glRasterPos2iv: std::mem::transmute::<*const c_void, _>(f("glRasterPos2iv")?),
                glRasterPos2sv: std::mem::transmute::<*const c_void, _>(f("glRasterPos2sv")?),
                glRasterPos3dv: std::mem::transmute::<*const c_void, _>(f("glRasterPos3dv")?),
                glRasterPos3fv: std::mem::transmute::<*const c_void, _>(f("glRasterPos3fv")?),
                glRasterPos3iv: std::mem::transmute::<*const c_void, _>(f("glRasterPos3iv")?),
                glRasterPos3sv: std::mem::transmute::<*const c_void, _>(f("glRasterPos3sv")?),
                glRasterPos4dv: std::mem::transmute::<*const c_void, _>(f("glRasterPos4dv")?),
                glRasterPos4fv: std::mem::transmute::<*const c_void, _>(f("glRasterPos4fv")?),
                glRasterPos4iv: std::mem::transmute::<*const c_void, _>(f("glRasterPos4iv")?),
                glRasterPos4sv: std::mem::transmute::<*const c_void, _>(f("glRasterPos4sv")?),
                glRectd: std::mem::transmute::<*const c_void, _>(f("glRectd")?),
                glRectf: std::mem::transmute::<*const c_void, _>(f("glRectf")?),
                glRecti: std::mem::transmute::<*const c_void, _>(f("glRecti")?),
                glRects: std::mem::transmute::<*const c_void, _>(f("glRects")?),
                glRectdv: std::mem::transmute::<*const c_void, _>(f("glRectdv")?),
                glRectfv: std::mem::transmute::<*const c_void, _>(f("glRectfv")?),
                glRectiv: std::mem::transmute::<*const c_void, _>(f("glRectiv")?),
                glRectsv: std::mem::transmute::<*const c_void, _>(f("glRectsv")?),
                glVertexPointer: std::mem::transmute::<*const c_void, _>(f("glVertexPointer")?),
                glNormalPointer: std::mem::transmute::<*const c_void, _>(f("glNormalPointer")?),
                glColorPointer: std::mem::transmute::<*const c_void, _>(f("glColorPointer")?),
                glIndexPointer: std::mem::transmute::<*const c_void, _>(f("glIndexPointer")?),
                glTexCoordPointer: std::mem::transmute::<*const c_void, _>(f("glTexCoordPointer")?),
                glEdgeFlagPointer: std::mem::transmute::<*const c_void, _>(f("glEdgeFlagPointer")?),
                glGetPointerv: std::mem::transmute::<*const c_void, _>(f("glGetPointerv")?),
                glArrayElement: std::mem::transmute::<*const c_void, _>(f("glArrayElement")?),
                glDrawArrays: std::mem::transmute::<*const c_void, _>(f("glDrawArrays")?),
                glDrawElements: std::mem::transmute::<*const c_void, _>(f("glDrawElements")?),
                glInterleavedArrays: std::mem::transmute::<*const c_void, _>(f("glInterleavedArrays")?),
                glShadeModel: std::mem::transmute::<*const c_void, _>(f("glShadeModel")?),
                glLightf: std::mem::transmute::<*const c_void, _>(f("glLightf")?),
                glLighti: std::mem::transmute::<*const c_void, _>(f("glLighti")?),
                glLightfv: std::mem::transmute::<*const c_void, _>(f("glLightfv")?),
                glLightiv: std::mem::transmute::<*const c_void, _>(f("glLightiv")?),
                glGetLightfv: std::mem::transmute::<*const c_void, _>(f("glGetLightfv")?),
                glGetLightiv: std::mem::transmute::<*const c_void, _>(f("glGetLightiv")?),
                glLightModelf: std::mem::transmute::<*const c_void, _>(f("glLightModelf")?),
                glLightModeli: std::mem::transmute::<*const c_void, _>(f("glLightModeli")?),
                glLightModelfv: std::mem::transmute::<*const c_void, _>(f("glLightModelfv")?),
                glLightModeliv: std::mem::transmute::<*const c_void, _>(f("glLightModeliv")?),
                glMaterialf: std::mem::transmute::<*const c_void, _>(f("glMaterialf")?),
                glMateriali: std::mem::transmute::<*const c_void, _>(f("glMateriali")?),
                glMaterialfv: std::mem::transmute::<*const c_void, _>(f("glMaterialfv")?),
                glMaterialiv: std::mem::transmute::<*const c_void, _>(f("glMaterialiv")?),
                glGetMaterialfv: std::mem::transmute::<*const c_void, _>(f("glGetMaterialfv")?),
                glGetMaterialiv: std::mem::transmute::<*const c_void, _>(f("glGetMaterialiv")?),
                glColorMaterial: std::mem::transmute::<*const c_void, _>(f("glColorMaterial")?),
                glPixelZoom: std::mem::transmute::<*const c_void, _>(f("glPixelZoom")?),
                glPixelStoref: std::mem::transmute::<*const c_void, _>(f("glPixelStoref")?),
                glPixelStorei: std::mem::transmute::<*const c_void, _>(f("glPixelStorei")?),
                glPixelTransferf: std::mem::transmute::<*const c_void, _>(f("glPixelTransferf")?),
                glPixelTransferi: std::mem::transmute::<*const c_void, _>(f("glPixelTransferi")?),
                glPixelMapfv: std::mem::transmute::<*const c_void, _>(f("glPixelMapfv")?),
                glPixelMapuiv: std::mem::transmute::<*const c_void, _>(f("glPixelMapuiv")?),
                glPixelMapusv: std::mem::transmute::<*const c_void, _>(f("glPixelMapusv")?),
                glGetPixelMapfv: std::mem::transmute::<*const c_void, _>(f("glGetPixelMapfv")?),
                glGetPixelMapuiv: std::mem::transmute::<*const c_void, _>(f("glGetPixelMapuiv")?),
                glGetPixelMapusv: std::mem::transmute::<*const c_void, _>(f("glGetPixelMapusv")?),
                glBitmap: std::mem::transmute::<*const c_void, _>(f("glBitmap")?),
                glReadPixels: std::mem::transmute::<*const c_void, _>(f("glReadPixels")?),
                glDrawPixels: std::mem::transmute::<*const c_void, _>(f("glDrawPixels")?),
                glCopyPixels: std::mem::transmute::<*const c_void, _>(f("glCopyPixels")?),
                glStencilFunc: std::mem::transmute::<*const c_void, _>(f("glStencilFunc")?),
                glStencilMask: std::mem::transmute::<*const c_void, _>(f("glStencilMask")?),
                glStencilOp: std::mem::transmute::<*const c_void, _>(f("glStencilOp")?),
                glClearStencil: std::mem::transmute::<*const c_void, _>(f("glClearStencil")?),
                glTexGend: std::mem::transmute::<*const c_void, _>(f("glTexGend")?),
                glTexGenf: std::mem::transmute::<*const c_void, _>(f("glTexGenf")?),
                glTexGeni: std::mem::transmute::<*const c_void, _>(f("glTexGeni")?),
                glTexGendv: std::mem::transmute::<*const c_void, _>(f("glTexGendv")?),
                glTexGenfv: std::mem::transmute::<*const c_void, _>(f("glTexGenfv")?),
                glTexGeniv: std::mem::transmute::<*const c_void, _>(f("glTexGeniv")?),
                glGetTexGendv: std::mem::transmute::<*const c_void, _>(f("glGetTexGendv")?),
                glGetTexGenfv: std::mem::transmute::<*const c_void, _>(f("glGetTexGenfv")?),
                glGetTexGeniv: std::mem::transmute::<*const c_void, _>(f("glGetTexGeniv")?),
                glTexEnvf: std::mem::transmute::<*const c_void, _>(f("glTexEnvf")?),
                glTexEnvi: std::mem::transmute::<*const c_void, _>(f("glTexEnvi")?),
                glTexEnvfv: std::mem::transmute::<*const c_void, _>(f("glTexEnvfv")?),
                glTexEnviv: std::mem::transmute::<*const c_void, _>(f("glTexEnviv")?),
                glGetTexEnvfv: std::mem::transmute::<*const c_void, _>(f("glGetTexEnvfv")?),
                glGetTexEnviv: std::mem::transmute::<*const c_void, _>(f("glGetTexEnviv")?),
                glTexParameterf: std::mem::transmute::<*const c_void, _>(f("glTexParameterf")?),
                glTexParameteri: std::mem::transmute::<*const c_void, _>(f("glTexParameteri")?),
                glTexParameterfv: std::mem::transmute::<*const c_void, _>(f("glTexParameterfv")?),
                glTexParameteriv: std::mem::transmute::<*const c_void, _>(f("glTexParameteriv")?),
                glGetTexParameterfv: std::mem::transmute::<*const c_void, _>(f("glGetTexParameterfv")?),
                glGetTexParameteriv: std::mem::transmute::<*const c_void, _>(f("glGetTexParameteriv")?),
                glGetTexLevelParameterfv: std::mem::transmute::<*const c_void, _>(f("glGetTexLevelParameterfv")?),
                glGetTexLevelParameteriv: std::mem::transmute::<*const c_void, _>(f("glGetTexLevelParameteriv")?),
                glTexImage1D: std::mem::transmute::<*const c_void, _>(f("glTexImage1D")?),
                glTexImage2D: std::mem::transmute::<*const c_void, _>(f("glTexImage2D")?),
                glGetTexImage: std::mem::transmute::<*const c_void, _>(f("glGetTexImage")?),
                glGenTextures: std::mem::transmute::<*const c_void, _>(f("glGenTextures")?),
                glDeleteTextures: std::mem::transmute::<*const c_void, _>(f("glDeleteTextures")?),
                glBindTexture: std::mem::transmute::<*const c_void, _>(f("glBindTexture")?),
                glPrioritizeTextures: std::mem::transmute::<*const c_void, _>(f("glPrioritizeTextures")?),
                glAreTexturesResident: std::mem::transmute::<*const c_void, _>(f("glAreTexturesResident")?),
                glIsTexture: std::mem::transmute::<*const c_void, _>(f("glIsTexture")?),
                glTexSubImage1D: std::mem::transmute::<*const c_void, _>(f("glTexSubImage1D")?),
                glTexSubImage2D: std::mem::transmute::<*const c_void, _>(f("glTexSubImage2D")?),
                glCopyTexImage1D: std::mem::transmute::<*const c_void, _>(f("glCopyTexImage1D")?),
                glCopyTexImage2D: std::mem::transmute::<*const c_void, _>(f("glCopyTexImage2D")?),
                glCopyTexSubImage1D: std::mem::transmute::<*const c_void, _>(f("glCopyTexSubImage1D")?),
                glCopyTexSubImage2D: std::mem::transmute::<*const c_void, _>(f("glCopyTexSubImage2D")?),
                glMap1d: std::mem::transmute::<*const c_void, _>(f("glMap1d")?),
                glMap1f: std::mem::transmute::<*const c_void, _>(f("glMap1f")?),
                glMap2d: std::mem::transmute::<*const c_void, _>(f("glMap2d")?),
                glMap2f: std::mem::transmute::<*const c_void, _>(f("glMap2f")?),
                glGetMapdv: std::mem::transmute::<*const c_void, _>(f("glGetMapdv")?),
                glGetMapfv: std::mem::transmute::<*const c_void, _>(f("glGetMapfv")?),
                glGetMapiv: std::mem::transmute::<*const c_void, _>(f("glGetMapiv")?),
                glEvalCoord1d: std::mem::transmute::<*const c_void, _>(f("glEvalCoord1d")?),
                glEvalCoord1f: std::mem::transmute::<*const c_void, _>(f("glEvalCoord1f")?),
                glEvalCoord1dv: std::mem::transmute::<*const c_void, _>(f("glEvalCoord1dv")?),
                glEvalCoord1fv: std::mem::transmute::<*const c_void, _>(f("glEvalCoord1fv")?),
                glEvalCoord2d: std::mem::transmute::<*const c_void, _>(f("glEvalCoord2d")?),
                glEvalCoord2f: std::mem::transmute::<*const c_void, _>(f("glEvalCoord2f")?),
                glEvalCoord2dv: std::mem::transmute::<*const c_void, _>(f("glEvalCoord2dv")?),
                glEvalCoord2fv: std::mem::transmute::<*const c_void, _>(f("glEvalCoord2fv")?),
                glMapGrid1d: std::mem::transmute::<*const c_void, _>(f("glMapGrid1d")?),
                glMapGrid1f: std::mem::transmute::<*const c_void, _>(f("glMapGrid1f")?),
                glMapGrid2d: std::mem::transmute::<*const c_void, _>(f("glMapGrid2d")?),
                glMapGrid2f: std::mem::transmute::<*const c_void, _>(f("glMapGrid2f")?),
                glEvalPoint1: std::mem::transmute::<*const c_void, _>(f("glEvalPoint1")?),
                glEvalPoint2: std::mem::transmute::<*const c_void, _>(f("glEvalPoint2")?),
                glEvalMesh1: std::mem::transmute::<*const c_void, _>(f("glEvalMesh1")?),
                glEvalMesh2: std::mem::transmute::<*const c_void, _>(f("glEvalMesh2")?),
                glFogf: std::mem::transmute::<*const c_void, _>(f("glFogf")?),
                glFogi: std::mem::transmute::<*const c_void, _>(f("glFogi")?),
                glFogfv: std::mem::transmute::<*const c_void, _>(f("glFogfv")?),
                glFogiv: std::mem::transmute::<*const c_void, _>(f("glFogiv")?),
                glFeedbackBuffer: std::mem::transmute::<*const c_void, _>(f("glFeedbackBuffer")?),
                glPassThrough: std::mem::transmute::<*const c_void, _>(f("glPassThrough")?),
                glSelectBuffer: std::mem::transmute::<*const c_void, _>(f("glSelectBuffer")?),
                glInitNames: std::mem::transmute::<*const c_void, _>(f("glInitNames")?),
                glLoadName: std::mem::transmute::<*const c_void, _>(f("glLoadName")?),
                glPushName: std::mem::transmute::<*const c_void, _>(f("glPushName")?),
                glPopName: std::mem::transmute::<*const c_void, _>(f("glPopName")?),
            })
        }
    }

    /// Rejoue un appel simple ou à vecteur ; `None` pour ceux qui
    /// demandent du code écrit à la main.
    ///
    /// # Safety
    /// Contexte OpenGL de ces fonctions courant sur ce thread.
    pub unsafe fn call(&self, op: u16, a: &[u32]) -> Option<()> {
        let w = |k: usize| a.get(k).copied().unwrap_or(0);
        let d = |k: usize| f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32);
        let v = |k: usize| { let mut b = [0u64; 32]; for (i, x) in a.iter().skip(k).take(64).enumerate() { b[i / 2] |= u64::from(*x) << (32 * (i % 2)); } b };
        let _ = (&d, &v);
        // SAFETY: arguments décodés selon la signature de chaque fonction ;
        // les vecteurs pointent vers des copies locales assez grandes.
        unsafe {
            match op {
                1 => (self.glClearIndex)(f32::from_bits(w(0))),
                2 => (self.glClearColor)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2)), f32::from_bits(w(3))),
                3 => (self.glClear)(w(0)),
                4 => (self.glIndexMask)(w(0)),
                5 => (self.glColorMask)(w(0) as u8, w(1) as u8, w(2) as u8, w(3) as u8),
                6 => (self.glAlphaFunc)(w(0), f32::from_bits(w(1))),
                7 => (self.glBlendFunc)(w(0), w(1)),
                8 => (self.glLogicOp)(w(0)),
                9 => (self.glCullFace)(w(0)),
                10 => (self.glFrontFace)(w(0)),
                11 => (self.glPointSize)(f32::from_bits(w(0))),
                12 => (self.glLineWidth)(f32::from_bits(w(0))),
                13 => (self.glLineStipple)(w(0) as i32, w(1) as u16),
                14 => (self.glPolygonMode)(w(0), w(1)),
                15 => (self.glPolygonOffset)(f32::from_bits(w(0)), f32::from_bits(w(1))),
                16 => { let v0 = v(0); (self.glPolygonStipple)(v0.as_ptr() as *const c_void); }
                18 => (self.glEdgeFlag)(w(0) as u8),
                19 => { let v0 = v(0); (self.glEdgeFlagv)(v0.as_ptr() as *const c_void); }
                20 => (self.glScissor)(w(0) as i32, w(1) as i32, w(2) as i32, w(3) as i32),
                21 => { let v0 = v(1); (self.glClipPlane)(w(0), v0.as_ptr() as *const c_void); }
                25 => (self.glEnable)(w(0)),
                26 => (self.glDisable)(w(0)),
                34 => (self.glPushAttrib)(w(0)),
                35 => (self.glPopAttrib)(),
                43 => (self.glHint)(w(0), w(1)),
                44 => (self.glClearDepth)(d(0)),
                45 => (self.glDepthFunc)(w(0)),
                46 => (self.glDepthMask)(w(0) as u8),
                47 => (self.glDepthRange)(d(0), d(2)),
                48 => (self.glClearAccum)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2)), f32::from_bits(w(3))),
                49 => (self.glAccum)(w(0), f32::from_bits(w(1))),
                50 => (self.glMatrixMode)(w(0)),
                51 => (self.glOrtho)(d(0), d(2), d(4), d(6), d(8), d(10)),
                52 => (self.glFrustum)(d(0), d(2), d(4), d(6), d(8), d(10)),
                53 => (self.glViewport)(w(0) as i32, w(1) as i32, w(2) as i32, w(3) as i32),
                54 => (self.glPushMatrix)(),
                55 => (self.glPopMatrix)(),
                56 => (self.glLoadIdentity)(),
                57 => { let v0 = v(0); (self.glLoadMatrixd)(v0.as_ptr() as *const c_void); }
                58 => { let v0 = v(0); (self.glLoadMatrixf)(v0.as_ptr() as *const c_void); }
                59 => { let v0 = v(0); (self.glMultMatrixd)(v0.as_ptr() as *const c_void); }
                60 => { let v0 = v(0); (self.glMultMatrixf)(v0.as_ptr() as *const c_void); }
                61 => (self.glRotated)(d(0), d(2), d(4), d(6)),
                62 => (self.glRotatef)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2)), f32::from_bits(w(3))),
                63 => (self.glScaled)(d(0), d(2), d(4)),
                64 => (self.glScalef)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2))),
                65 => (self.glTranslated)(d(0), d(2), d(4)),
                66 => (self.glTranslatef)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2))),
                68 => (self.glDeleteLists)(w(0), w(1) as i32),
                70 => (self.glNewList)(w(0), w(1)),
                71 => (self.glEndList)(),
                72 => (self.glCallList)(w(0)),
                74 => (self.glListBase)(w(0)),
                75 => (self.glBegin)(w(0)),
                76 => (self.glEnd)(),
                77 => (self.glVertex2d)(d(0), d(2)),
                78 => (self.glVertex2f)(f32::from_bits(w(0)), f32::from_bits(w(1))),
                79 => (self.glVertex2i)(w(0) as i32, w(1) as i32),
                80 => (self.glVertex2s)(w(0) as i16, w(1) as i16),
                81 => (self.glVertex3d)(d(0), d(2), d(4)),
                82 => (self.glVertex3f)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2))),
                83 => (self.glVertex3i)(w(0) as i32, w(1) as i32, w(2) as i32),
                84 => (self.glVertex3s)(w(0) as i16, w(1) as i16, w(2) as i16),
                85 => (self.glVertex4d)(d(0), d(2), d(4), d(6)),
                86 => (self.glVertex4f)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2)), f32::from_bits(w(3))),
                87 => (self.glVertex4i)(w(0) as i32, w(1) as i32, w(2) as i32, w(3) as i32),
                88 => (self.glVertex4s)(w(0) as i16, w(1) as i16, w(2) as i16, w(3) as i16),
                89 => { let v0 = v(0); (self.glVertex2dv)(v0.as_ptr() as *const c_void); }
                90 => { let v0 = v(0); (self.glVertex2fv)(v0.as_ptr() as *const c_void); }
                91 => { let v0 = v(0); (self.glVertex2iv)(v0.as_ptr() as *const c_void); }
                92 => { let v0 = v(0); (self.glVertex2sv)(v0.as_ptr() as *const c_void); }
                93 => { let v0 = v(0); (self.glVertex3dv)(v0.as_ptr() as *const c_void); }
                94 => { let v0 = v(0); (self.glVertex3fv)(v0.as_ptr() as *const c_void); }
                95 => { let v0 = v(0); (self.glVertex3iv)(v0.as_ptr() as *const c_void); }
                96 => { let v0 = v(0); (self.glVertex3sv)(v0.as_ptr() as *const c_void); }
                97 => { let v0 = v(0); (self.glVertex4dv)(v0.as_ptr() as *const c_void); }
                98 => { let v0 = v(0); (self.glVertex4fv)(v0.as_ptr() as *const c_void); }
                99 => { let v0 = v(0); (self.glVertex4iv)(v0.as_ptr() as *const c_void); }
                100 => { let v0 = v(0); (self.glVertex4sv)(v0.as_ptr() as *const c_void); }
                101 => (self.glNormal3b)(w(0) as i8, w(1) as i8, w(2) as i8),
                102 => (self.glNormal3d)(d(0), d(2), d(4)),
                103 => (self.glNormal3f)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2))),
                104 => (self.glNormal3i)(w(0) as i32, w(1) as i32, w(2) as i32),
                105 => (self.glNormal3s)(w(0) as i16, w(1) as i16, w(2) as i16),
                106 => { let v0 = v(0); (self.glNormal3bv)(v0.as_ptr() as *const c_void); }
                107 => { let v0 = v(0); (self.glNormal3dv)(v0.as_ptr() as *const c_void); }
                108 => { let v0 = v(0); (self.glNormal3fv)(v0.as_ptr() as *const c_void); }
                109 => { let v0 = v(0); (self.glNormal3iv)(v0.as_ptr() as *const c_void); }
                110 => { let v0 = v(0); (self.glNormal3sv)(v0.as_ptr() as *const c_void); }
                111 => (self.glIndexd)(d(0)),
                112 => (self.glIndexf)(f32::from_bits(w(0))),
                113 => (self.glIndexi)(w(0) as i32),
                114 => (self.glIndexs)(w(0) as i16),
                115 => (self.glIndexub)(w(0) as u8),
                116 => { let v0 = v(0); (self.glIndexdv)(v0.as_ptr() as *const c_void); }
                117 => { let v0 = v(0); (self.glIndexfv)(v0.as_ptr() as *const c_void); }
                118 => { let v0 = v(0); (self.glIndexiv)(v0.as_ptr() as *const c_void); }
                119 => { let v0 = v(0); (self.glIndexsv)(v0.as_ptr() as *const c_void); }
                120 => { let v0 = v(0); (self.glIndexubv)(v0.as_ptr() as *const c_void); }
                121 => (self.glColor3b)(w(0) as i8, w(1) as i8, w(2) as i8),
                122 => (self.glColor3d)(d(0), d(2), d(4)),
                123 => (self.glColor3f)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2))),
                124 => (self.glColor3i)(w(0) as i32, w(1) as i32, w(2) as i32),
                125 => (self.glColor3s)(w(0) as i16, w(1) as i16, w(2) as i16),
                126 => (self.glColor3ub)(w(0) as u8, w(1) as u8, w(2) as u8),
                127 => (self.glColor3ui)(w(0), w(1), w(2)),
                128 => (self.glColor3us)(w(0) as u16, w(1) as u16, w(2) as u16),
                129 => (self.glColor4b)(w(0) as i8, w(1) as i8, w(2) as i8, w(3) as i8),
                130 => (self.glColor4d)(d(0), d(2), d(4), d(6)),
                131 => (self.glColor4f)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2)), f32::from_bits(w(3))),
                132 => (self.glColor4i)(w(0) as i32, w(1) as i32, w(2) as i32, w(3) as i32),
                133 => (self.glColor4s)(w(0) as i16, w(1) as i16, w(2) as i16, w(3) as i16),
                134 => (self.glColor4ub)(w(0) as u8, w(1) as u8, w(2) as u8, w(3) as u8),
                135 => (self.glColor4ui)(w(0), w(1), w(2), w(3)),
                136 => (self.glColor4us)(w(0) as u16, w(1) as u16, w(2) as u16, w(3) as u16),
                137 => { let v0 = v(0); (self.glColor3bv)(v0.as_ptr() as *const c_void); }
                138 => { let v0 = v(0); (self.glColor3dv)(v0.as_ptr() as *const c_void); }
                139 => { let v0 = v(0); (self.glColor3fv)(v0.as_ptr() as *const c_void); }
                140 => { let v0 = v(0); (self.glColor3iv)(v0.as_ptr() as *const c_void); }
                141 => { let v0 = v(0); (self.glColor3sv)(v0.as_ptr() as *const c_void); }
                142 => { let v0 = v(0); (self.glColor3ubv)(v0.as_ptr() as *const c_void); }
                143 => { let v0 = v(0); (self.glColor3uiv)(v0.as_ptr() as *const c_void); }
                144 => { let v0 = v(0); (self.glColor3usv)(v0.as_ptr() as *const c_void); }
                145 => { let v0 = v(0); (self.glColor4bv)(v0.as_ptr() as *const c_void); }
                146 => { let v0 = v(0); (self.glColor4dv)(v0.as_ptr() as *const c_void); }
                147 => { let v0 = v(0); (self.glColor4fv)(v0.as_ptr() as *const c_void); }
                148 => { let v0 = v(0); (self.glColor4iv)(v0.as_ptr() as *const c_void); }
                149 => { let v0 = v(0); (self.glColor4sv)(v0.as_ptr() as *const c_void); }
                150 => { let v0 = v(0); (self.glColor4ubv)(v0.as_ptr() as *const c_void); }
                151 => { let v0 = v(0); (self.glColor4uiv)(v0.as_ptr() as *const c_void); }
                152 => { let v0 = v(0); (self.glColor4usv)(v0.as_ptr() as *const c_void); }
                153 => (self.glTexCoord1d)(d(0)),
                154 => (self.glTexCoord1f)(f32::from_bits(w(0))),
                155 => (self.glTexCoord1i)(w(0) as i32),
                156 => (self.glTexCoord1s)(w(0) as i16),
                157 => (self.glTexCoord2d)(d(0), d(2)),
                158 => (self.glTexCoord2f)(f32::from_bits(w(0)), f32::from_bits(w(1))),
                159 => (self.glTexCoord2i)(w(0) as i32, w(1) as i32),
                160 => (self.glTexCoord2s)(w(0) as i16, w(1) as i16),
                161 => (self.glTexCoord3d)(d(0), d(2), d(4)),
                162 => (self.glTexCoord3f)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2))),
                163 => (self.glTexCoord3i)(w(0) as i32, w(1) as i32, w(2) as i32),
                164 => (self.glTexCoord3s)(w(0) as i16, w(1) as i16, w(2) as i16),
                165 => (self.glTexCoord4d)(d(0), d(2), d(4), d(6)),
                166 => (self.glTexCoord4f)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2)), f32::from_bits(w(3))),
                167 => (self.glTexCoord4i)(w(0) as i32, w(1) as i32, w(2) as i32, w(3) as i32),
                168 => (self.glTexCoord4s)(w(0) as i16, w(1) as i16, w(2) as i16, w(3) as i16),
                169 => { let v0 = v(0); (self.glTexCoord1dv)(v0.as_ptr() as *const c_void); }
                170 => { let v0 = v(0); (self.glTexCoord1fv)(v0.as_ptr() as *const c_void); }
                171 => { let v0 = v(0); (self.glTexCoord1iv)(v0.as_ptr() as *const c_void); }
                172 => { let v0 = v(0); (self.glTexCoord1sv)(v0.as_ptr() as *const c_void); }
                173 => { let v0 = v(0); (self.glTexCoord2dv)(v0.as_ptr() as *const c_void); }
                174 => { let v0 = v(0); (self.glTexCoord2fv)(v0.as_ptr() as *const c_void); }
                175 => { let v0 = v(0); (self.glTexCoord2iv)(v0.as_ptr() as *const c_void); }
                176 => { let v0 = v(0); (self.glTexCoord2sv)(v0.as_ptr() as *const c_void); }
                177 => { let v0 = v(0); (self.glTexCoord3dv)(v0.as_ptr() as *const c_void); }
                178 => { let v0 = v(0); (self.glTexCoord3fv)(v0.as_ptr() as *const c_void); }
                179 => { let v0 = v(0); (self.glTexCoord3iv)(v0.as_ptr() as *const c_void); }
                180 => { let v0 = v(0); (self.glTexCoord3sv)(v0.as_ptr() as *const c_void); }
                181 => { let v0 = v(0); (self.glTexCoord4dv)(v0.as_ptr() as *const c_void); }
                182 => { let v0 = v(0); (self.glTexCoord4fv)(v0.as_ptr() as *const c_void); }
                183 => { let v0 = v(0); (self.glTexCoord4iv)(v0.as_ptr() as *const c_void); }
                184 => { let v0 = v(0); (self.glTexCoord4sv)(v0.as_ptr() as *const c_void); }
                185 => (self.glRasterPos2d)(d(0), d(2)),
                186 => (self.glRasterPos2f)(f32::from_bits(w(0)), f32::from_bits(w(1))),
                187 => (self.glRasterPos2i)(w(0) as i32, w(1) as i32),
                188 => (self.glRasterPos2s)(w(0) as i16, w(1) as i16),
                189 => (self.glRasterPos3d)(d(0), d(2), d(4)),
                190 => (self.glRasterPos3f)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2))),
                191 => (self.glRasterPos3i)(w(0) as i32, w(1) as i32, w(2) as i32),
                192 => (self.glRasterPos3s)(w(0) as i16, w(1) as i16, w(2) as i16),
                193 => (self.glRasterPos4d)(d(0), d(2), d(4), d(6)),
                194 => (self.glRasterPos4f)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2)), f32::from_bits(w(3))),
                195 => (self.glRasterPos4i)(w(0) as i32, w(1) as i32, w(2) as i32, w(3) as i32),
                196 => (self.glRasterPos4s)(w(0) as i16, w(1) as i16, w(2) as i16, w(3) as i16),
                197 => { let v0 = v(0); (self.glRasterPos2dv)(v0.as_ptr() as *const c_void); }
                198 => { let v0 = v(0); (self.glRasterPos2fv)(v0.as_ptr() as *const c_void); }
                199 => { let v0 = v(0); (self.glRasterPos2iv)(v0.as_ptr() as *const c_void); }
                200 => { let v0 = v(0); (self.glRasterPos2sv)(v0.as_ptr() as *const c_void); }
                201 => { let v0 = v(0); (self.glRasterPos3dv)(v0.as_ptr() as *const c_void); }
                202 => { let v0 = v(0); (self.glRasterPos3fv)(v0.as_ptr() as *const c_void); }
                203 => { let v0 = v(0); (self.glRasterPos3iv)(v0.as_ptr() as *const c_void); }
                204 => { let v0 = v(0); (self.glRasterPos3sv)(v0.as_ptr() as *const c_void); }
                205 => { let v0 = v(0); (self.glRasterPos4dv)(v0.as_ptr() as *const c_void); }
                206 => { let v0 = v(0); (self.glRasterPos4fv)(v0.as_ptr() as *const c_void); }
                207 => { let v0 = v(0); (self.glRasterPos4iv)(v0.as_ptr() as *const c_void); }
                208 => { let v0 = v(0); (self.glRasterPos4sv)(v0.as_ptr() as *const c_void); }
                209 => (self.glRectd)(d(0), d(2), d(4), d(6)),
                210 => (self.glRectf)(f32::from_bits(w(0)), f32::from_bits(w(1)), f32::from_bits(w(2)), f32::from_bits(w(3))),
                211 => (self.glRecti)(w(0) as i32, w(1) as i32, w(2) as i32, w(3) as i32),
                212 => (self.glRects)(w(0) as i16, w(1) as i16, w(2) as i16, w(3) as i16),
                213 => { let v0 = v(0); let v1 = v(4); (self.glRectdv)(v0.as_ptr() as *const c_void, v1.as_ptr() as *const c_void); }
                214 => { let v0 = v(0); let v1 = v(2); (self.glRectfv)(v0.as_ptr() as *const c_void, v1.as_ptr() as *const c_void); }
                215 => { let v0 = v(0); let v1 = v(2); (self.glRectiv)(v0.as_ptr() as *const c_void, v1.as_ptr() as *const c_void); }
                216 => { let v0 = v(0); let v1 = v(1); (self.glRectsv)(v0.as_ptr() as *const c_void, v1.as_ptr() as *const c_void); }
                228 => (self.glShadeModel)(w(0)),
                229 => (self.glLightf)(w(0), w(1), f32::from_bits(w(2))),
                230 => (self.glLighti)(w(0), w(1), w(2) as i32),
                231 => { let v0 = v(2); (self.glLightfv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                232 => { let v0 = v(2); (self.glLightiv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                235 => (self.glLightModelf)(w(0), f32::from_bits(w(1))),
                236 => (self.glLightModeli)(w(0), w(1) as i32),
                237 => { let v0 = v(1); (self.glLightModelfv)(w(0), v0.as_ptr() as *const c_void); }
                238 => { let v0 = v(1); (self.glLightModeliv)(w(0), v0.as_ptr() as *const c_void); }
                239 => (self.glMaterialf)(w(0), w(1), f32::from_bits(w(2))),
                240 => (self.glMateriali)(w(0), w(1), w(2) as i32),
                241 => { let v0 = v(2); (self.glMaterialfv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                242 => { let v0 = v(2); (self.glMaterialiv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                245 => (self.glColorMaterial)(w(0), w(1)),
                246 => (self.glPixelZoom)(f32::from_bits(w(0)), f32::from_bits(w(1))),
                247 => (self.glPixelStoref)(w(0), f32::from_bits(w(1))),
                248 => (self.glPixelStorei)(w(0), w(1) as i32),
                249 => (self.glPixelTransferf)(w(0), f32::from_bits(w(1))),
                250 => (self.glPixelTransferi)(w(0), w(1) as i32),
                260 => (self.glCopyPixels)(w(0) as i32, w(1) as i32, w(2) as i32, w(3) as i32, w(4)),
                261 => (self.glStencilFunc)(w(0), w(1) as i32, w(2)),
                262 => (self.glStencilMask)(w(0)),
                263 => (self.glStencilOp)(w(0), w(1), w(2)),
                264 => (self.glClearStencil)(w(0) as i32),
                265 => (self.glTexGend)(w(0), w(1), d(2)),
                266 => (self.glTexGenf)(w(0), w(1), f32::from_bits(w(2))),
                267 => (self.glTexGeni)(w(0), w(1), w(2) as i32),
                268 => { let v0 = v(2); (self.glTexGendv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                269 => { let v0 = v(2); (self.glTexGenfv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                270 => { let v0 = v(2); (self.glTexGeniv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                274 => (self.glTexEnvf)(w(0), w(1), f32::from_bits(w(2))),
                275 => (self.glTexEnvi)(w(0), w(1), w(2) as i32),
                276 => { let v0 = v(2); (self.glTexEnvfv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                277 => { let v0 = v(2); (self.glTexEnviv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                280 => (self.glTexParameterf)(w(0), w(1), f32::from_bits(w(2))),
                281 => (self.glTexParameteri)(w(0), w(1), w(2) as i32),
                282 => { let v0 = v(2); (self.glTexParameterfv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                283 => { let v0 = v(2); (self.glTexParameteriv)(w(0), w(1), v0.as_ptr() as *const c_void); }
                293 => (self.glBindTexture)(w(0), w(1)),
                299 => (self.glCopyTexImage1D)(w(0), w(1) as i32, w(2), w(3) as i32, w(4) as i32, w(5) as i32, w(6) as i32),
                300 => (self.glCopyTexImage2D)(w(0), w(1) as i32, w(2), w(3) as i32, w(4) as i32, w(5) as i32, w(6) as i32, w(7) as i32),
                301 => (self.glCopyTexSubImage1D)(w(0), w(1) as i32, w(2) as i32, w(3) as i32, w(4) as i32, w(5) as i32),
                302 => (self.glCopyTexSubImage2D)(w(0), w(1) as i32, w(2) as i32, w(3) as i32, w(4) as i32, w(5) as i32, w(6) as i32, w(7) as i32),
                310 => (self.glEvalCoord1d)(d(0)),
                311 => (self.glEvalCoord1f)(f32::from_bits(w(0))),
                312 => { let v0 = v(0); (self.glEvalCoord1dv)(v0.as_ptr() as *const c_void); }
                313 => { let v0 = v(0); (self.glEvalCoord1fv)(v0.as_ptr() as *const c_void); }
                314 => (self.glEvalCoord2d)(d(0), d(2)),
                315 => (self.glEvalCoord2f)(f32::from_bits(w(0)), f32::from_bits(w(1))),
                316 => { let v0 = v(0); (self.glEvalCoord2dv)(v0.as_ptr() as *const c_void); }
                317 => { let v0 = v(0); (self.glEvalCoord2fv)(v0.as_ptr() as *const c_void); }
                318 => (self.glMapGrid1d)(w(0) as i32, d(1), d(3)),
                319 => (self.glMapGrid1f)(w(0) as i32, f32::from_bits(w(1)), f32::from_bits(w(2))),
                320 => (self.glMapGrid2d)(w(0) as i32, d(1), d(3), w(5) as i32, d(6), d(8)),
                321 => (self.glMapGrid2f)(w(0) as i32, f32::from_bits(w(1)), f32::from_bits(w(2)), w(3) as i32, f32::from_bits(w(4)), f32::from_bits(w(5))),
                322 => (self.glEvalPoint1)(w(0) as i32),
                323 => (self.glEvalPoint2)(w(0) as i32, w(1) as i32),
                324 => (self.glEvalMesh1)(w(0), w(1) as i32, w(2) as i32),
                325 => (self.glEvalMesh2)(w(0), w(1) as i32, w(2) as i32, w(3) as i32, w(4) as i32),
                326 => (self.glFogf)(w(0), f32::from_bits(w(1))),
                327 => (self.glFogi)(w(0), w(1) as i32),
                328 => { let v0 = v(1); (self.glFogfv)(w(0), v0.as_ptr() as *const c_void); }
                329 => { let v0 = v(1); (self.glFogiv)(w(0), v0.as_ptr() as *const c_void); }
                331 => (self.glPassThrough)(f32::from_bits(w(0))),
                333 => (self.glInitNames)(),
                334 => (self.glLoadName)(w(0)),
                335 => (self.glPushName)(w(0)),
                336 => (self.glPopName)(),
                _ => return None,
            }
        }
        Some(())
    }
}

/// Numéros des fonctions d'extension (glext.txt).
pub mod opx {
    pub const glBlendColorEXT: u16 = 0x1000;
    pub const glBlendEquationEXT: u16 = 0x1001;
    pub const glBlendFuncSeparateEXT: u16 = 0x1002;
    pub const glBlendEquationSeparateEXT: u16 = 0x1003;
    pub const glSecondaryColor3fEXT: u16 = 0x1004;
    pub const glSecondaryColor3fvEXT: u16 = 0x1005;
    pub const glSecondaryColor3ubEXT: u16 = 0x1006;
    pub const glSecondaryColor3ubvEXT: u16 = 0x1007;
    pub const glSecondaryColorPointerEXT: u16 = 0x1008;
    pub const glFogCoordfEXT: u16 = 0x1009;
    pub const glFogCoordfvEXT: u16 = 0x100A;
    pub const glFogCoorddEXT: u16 = 0x100B;
    pub const glFogCoorddvEXT: u16 = 0x100C;
    pub const glFogCoordPointerEXT: u16 = 0x100D;
    pub const glCompressedTexImage2DARB: u16 = 0x100E;
    pub const glCompressedTexSubImage2DARB: u16 = 0x100F;
    pub const glTexImage3DEXT: u16 = 0x1010;
    pub const glTexSubImage3DEXT: u16 = 0x1011;
    pub const glActiveStencilFaceEXT: u16 = 0x1012;
    pub const glPointParameteriNV: u16 = 0x1013;
    pub const glSampleCoverageARB: u16 = 0x1014;
    pub const glIsRenderbufferEXT: u16 = 0x1015;
    pub const glBindRenderbufferEXT: u16 = 0x1016;
    pub const glDeleteRenderbuffersEXT: u16 = 0x1017;
    pub const glGenRenderbuffersEXT: u16 = 0x1018;
    pub const glRenderbufferStorageEXT: u16 = 0x1019;
    pub const glGetRenderbufferParameterivEXT: u16 = 0x101A;
    pub const glIsFramebufferEXT: u16 = 0x101B;
    pub const glBindFramebufferEXT: u16 = 0x101C;
    pub const glDeleteFramebuffersEXT: u16 = 0x101D;
    pub const glGenFramebuffersEXT: u16 = 0x101E;
    pub const glCheckFramebufferStatusEXT: u16 = 0x101F;
    pub const glFramebufferTexture1DEXT: u16 = 0x1020;
    pub const glFramebufferTexture2DEXT: u16 = 0x1021;
    pub const glFramebufferTexture3DEXT: u16 = 0x1022;
    pub const glFramebufferRenderbufferEXT: u16 = 0x1023;
    pub const glGetFramebufferAttachmentParameterivEXT: u16 = 0x1024;
    pub const glGenerateMipmapEXT: u16 = 0x1025;
    pub const glBlitFramebufferEXT: u16 = 0x1026;
    pub const glVertexAttrib1sARB: u16 = 0x1027;
    pub const glVertexAttrib1svARB: u16 = 0x1028;
    pub const glVertexAttrib1fARB: u16 = 0x1029;
    pub const glVertexAttrib1fvARB: u16 = 0x102A;
    pub const glVertexAttrib1dARB: u16 = 0x102B;
    pub const glVertexAttrib1dvARB: u16 = 0x102C;
    pub const glVertexAttrib2sARB: u16 = 0x102D;
    pub const glVertexAttrib2svARB: u16 = 0x102E;
    pub const glVertexAttrib2fARB: u16 = 0x102F;
    pub const glVertexAttrib2fvARB: u16 = 0x1030;
    pub const glVertexAttrib2dARB: u16 = 0x1031;
    pub const glVertexAttrib2dvARB: u16 = 0x1032;
    pub const glVertexAttrib3sARB: u16 = 0x1033;
    pub const glVertexAttrib3svARB: u16 = 0x1034;
    pub const glVertexAttrib3fARB: u16 = 0x1035;
    pub const glVertexAttrib3fvARB: u16 = 0x1036;
    pub const glVertexAttrib3dARB: u16 = 0x1037;
    pub const glVertexAttrib3dvARB: u16 = 0x1038;
    pub const glVertexAttrib4sARB: u16 = 0x1039;
    pub const glVertexAttrib4svARB: u16 = 0x103A;
    pub const glVertexAttrib4fARB: u16 = 0x103B;
    pub const glVertexAttrib4fvARB: u16 = 0x103C;
    pub const glVertexAttrib4dARB: u16 = 0x103D;
    pub const glVertexAttrib4dvARB: u16 = 0x103E;
    pub const glVertexAttrib4bvARB: u16 = 0x103F;
    pub const glVertexAttrib4NbvARB: u16 = 0x1040;
    pub const glVertexAttrib4ivARB: u16 = 0x1041;
    pub const glVertexAttrib4NivARB: u16 = 0x1042;
    pub const glVertexAttrib4ubvARB: u16 = 0x1043;
    pub const glVertexAttrib4NubvARB: u16 = 0x1044;
    pub const glVertexAttrib4usvARB: u16 = 0x1045;
    pub const glVertexAttrib4NusvARB: u16 = 0x1046;
    pub const glVertexAttrib4uivARB: u16 = 0x1047;
    pub const glVertexAttrib4NuivARB: u16 = 0x1048;
    pub const glVertexAttrib4NsvARB: u16 = 0x1049;
    pub const glVertexAttrib4NubARB: u16 = 0x104A;
    pub const glVertexAttribPointerARB: u16 = 0x104B;
    pub const glEnableVertexAttribArrayARB: u16 = 0x104C;
    pub const glDisableVertexAttribArrayARB: u16 = 0x104D;
    pub const glProgramStringARB: u16 = 0x104E;
    pub const glBindProgramARB: u16 = 0x104F;
    pub const glDeleteProgramsARB: u16 = 0x1050;
    pub const glGenProgramsARB: u16 = 0x1051;
    pub const glProgramEnvParameter4dARB: u16 = 0x1052;
    pub const glProgramEnvParameter4dvARB: u16 = 0x1053;
    pub const glProgramEnvParameter4fARB: u16 = 0x1054;
    pub const glProgramEnvParameter4fvARB: u16 = 0x1055;
    pub const glProgramLocalParameter4dARB: u16 = 0x1056;
    pub const glProgramLocalParameter4dvARB: u16 = 0x1057;
    pub const glProgramLocalParameter4fARB: u16 = 0x1058;
    pub const glProgramLocalParameter4fvARB: u16 = 0x1059;
    pub const glProgramEnvParameters4fvEXT: u16 = 0x105A;
    pub const glProgramLocalParameters4fvEXT: u16 = 0x105B;
    pub const glGetProgramEnvParameterdvARB: u16 = 0x105C;
    pub const glGetProgramEnvParameterfvARB: u16 = 0x105D;
    pub const glGetProgramLocalParameterdvARB: u16 = 0x105E;
    pub const glGetProgramLocalParameterfvARB: u16 = 0x105F;
    pub const glGetProgramivARB: u16 = 0x1060;
    pub const glGetVertexAttribdvARB: u16 = 0x1061;
    pub const glGetVertexAttribfvARB: u16 = 0x1062;
    pub const glGetVertexAttribivARB: u16 = 0x1063;
    pub const glIsProgramARB: u16 = 0x1064;
    pub const glShaderSourceARB: u16 = 0x1065;
    pub const glShaderSourceBARE86: u16 = 0x1066;
    pub const glDeleteObjectARB: u16 = 0x1067;
    pub const glGetHandleARB: u16 = 0x1068;
    pub const glDetachObjectARB: u16 = 0x1069;
    pub const glCreateShaderObjectARB: u16 = 0x106A;
    pub const glCompileShaderARB: u16 = 0x106B;
    pub const glCreateProgramObjectARB: u16 = 0x106C;
    pub const glAttachObjectARB: u16 = 0x106D;
    pub const glLinkProgramARB: u16 = 0x106E;
    pub const glUseProgramObjectARB: u16 = 0x106F;
    pub const glValidateProgramARB: u16 = 0x1070;
    pub const glUniform1fARB: u16 = 0x1071;
    pub const glUniform2fARB: u16 = 0x1072;
    pub const glUniform3fARB: u16 = 0x1073;
    pub const glUniform4fARB: u16 = 0x1074;
    pub const glUniform1iARB: u16 = 0x1075;
    pub const glUniform2iARB: u16 = 0x1076;
    pub const glUniform3iARB: u16 = 0x1077;
    pub const glUniform4iARB: u16 = 0x1078;
    pub const glUniform1fvARB: u16 = 0x1079;
    pub const glUniform2fvARB: u16 = 0x107A;
    pub const glUniform3fvARB: u16 = 0x107B;
    pub const glUniform4fvARB: u16 = 0x107C;
    pub const glUniform1ivARB: u16 = 0x107D;
    pub const glUniform2ivARB: u16 = 0x107E;
    pub const glUniform3ivARB: u16 = 0x107F;
    pub const glUniform4ivARB: u16 = 0x1080;
    pub const glUniformMatrix2fvARB: u16 = 0x1081;
    pub const glUniformMatrix3fvARB: u16 = 0x1082;
    pub const glUniformMatrix4fvARB: u16 = 0x1083;
    pub const glGetObjectParameterfvARB: u16 = 0x1084;
    pub const glGetObjectParameterivARB: u16 = 0x1085;
    pub const glGetInfoLogARB: u16 = 0x1086;
    pub const glGetAttachedObjectsARB: u16 = 0x1087;
    pub const glGetUniformLocationARB: u16 = 0x1088;
    pub const glGetActiveUniformARB: u16 = 0x1089;
    pub const glGetUniformfvARB: u16 = 0x108A;
    pub const glGetUniformivARB: u16 = 0x108B;
    pub const glGetShaderSourceARB: u16 = 0x108C;
    pub const glBindAttribLocationARB: u16 = 0x108D;
    pub const glGetActiveAttribARB: u16 = 0x108E;
    pub const glGetAttribLocationARB: u16 = 0x108F;
    pub const glCompressedTexImage3DARB: u16 = 0x1090;
    pub const glCompressedTexSubImage3DARB: u16 = 0x1091;
    pub const glCompressedTexImage1DARB: u16 = 0x1092;
    pub const glCompressedTexSubImage1DARB: u16 = 0x1093;
    pub const glGetCompressedTexImageARB: u16 = 0x1094;
    pub const BASE: u16 = 0x1000;
    pub const END: u16 = 0x1095;
}

/// Noms des fonctions d'extension, par numéro moins `opx::BASE` (traces).
pub const EXT_NAMES: [&str; 149] = [
    "glBlendColorEXT",
    "glBlendEquationEXT",
    "glBlendFuncSeparateEXT",
    "glBlendEquationSeparateEXT",
    "glSecondaryColor3fEXT",
    "glSecondaryColor3fvEXT",
    "glSecondaryColor3ubEXT",
    "glSecondaryColor3ubvEXT",
    "glSecondaryColorPointerEXT",
    "glFogCoordfEXT",
    "glFogCoordfvEXT",
    "glFogCoorddEXT",
    "glFogCoorddvEXT",
    "glFogCoordPointerEXT",
    "glCompressedTexImage2DARB",
    "glCompressedTexSubImage2DARB",
    "glTexImage3DEXT",
    "glTexSubImage3DEXT",
    "glActiveStencilFaceEXT",
    "glPointParameteriNV",
    "glSampleCoverageARB",
    "glIsRenderbufferEXT",
    "glBindRenderbufferEXT",
    "glDeleteRenderbuffersEXT",
    "glGenRenderbuffersEXT",
    "glRenderbufferStorageEXT",
    "glGetRenderbufferParameterivEXT",
    "glIsFramebufferEXT",
    "glBindFramebufferEXT",
    "glDeleteFramebuffersEXT",
    "glGenFramebuffersEXT",
    "glCheckFramebufferStatusEXT",
    "glFramebufferTexture1DEXT",
    "glFramebufferTexture2DEXT",
    "glFramebufferTexture3DEXT",
    "glFramebufferRenderbufferEXT",
    "glGetFramebufferAttachmentParameterivEXT",
    "glGenerateMipmapEXT",
    "glBlitFramebufferEXT",
    "glVertexAttrib1sARB",
    "glVertexAttrib1svARB",
    "glVertexAttrib1fARB",
    "glVertexAttrib1fvARB",
    "glVertexAttrib1dARB",
    "glVertexAttrib1dvARB",
    "glVertexAttrib2sARB",
    "glVertexAttrib2svARB",
    "glVertexAttrib2fARB",
    "glVertexAttrib2fvARB",
    "glVertexAttrib2dARB",
    "glVertexAttrib2dvARB",
    "glVertexAttrib3sARB",
    "glVertexAttrib3svARB",
    "glVertexAttrib3fARB",
    "glVertexAttrib3fvARB",
    "glVertexAttrib3dARB",
    "glVertexAttrib3dvARB",
    "glVertexAttrib4sARB",
    "glVertexAttrib4svARB",
    "glVertexAttrib4fARB",
    "glVertexAttrib4fvARB",
    "glVertexAttrib4dARB",
    "glVertexAttrib4dvARB",
    "glVertexAttrib4bvARB",
    "glVertexAttrib4NbvARB",
    "glVertexAttrib4ivARB",
    "glVertexAttrib4NivARB",
    "glVertexAttrib4ubvARB",
    "glVertexAttrib4NubvARB",
    "glVertexAttrib4usvARB",
    "glVertexAttrib4NusvARB",
    "glVertexAttrib4uivARB",
    "glVertexAttrib4NuivARB",
    "glVertexAttrib4NsvARB",
    "glVertexAttrib4NubARB",
    "glVertexAttribPointerARB",
    "glEnableVertexAttribArrayARB",
    "glDisableVertexAttribArrayARB",
    "glProgramStringARB",
    "glBindProgramARB",
    "glDeleteProgramsARB",
    "glGenProgramsARB",
    "glProgramEnvParameter4dARB",
    "glProgramEnvParameter4dvARB",
    "glProgramEnvParameter4fARB",
    "glProgramEnvParameter4fvARB",
    "glProgramLocalParameter4dARB",
    "glProgramLocalParameter4dvARB",
    "glProgramLocalParameter4fARB",
    "glProgramLocalParameter4fvARB",
    "glProgramEnvParameters4fvEXT",
    "glProgramLocalParameters4fvEXT",
    "glGetProgramEnvParameterdvARB",
    "glGetProgramEnvParameterfvARB",
    "glGetProgramLocalParameterdvARB",
    "glGetProgramLocalParameterfvARB",
    "glGetProgramivARB",
    "glGetVertexAttribdvARB",
    "glGetVertexAttribfvARB",
    "glGetVertexAttribivARB",
    "glIsProgramARB",
    "glShaderSourceARB",
    "glShaderSourceBARE86",
    "glDeleteObjectARB",
    "glGetHandleARB",
    "glDetachObjectARB",
    "glCreateShaderObjectARB",
    "glCompileShaderARB",
    "glCreateProgramObjectARB",
    "glAttachObjectARB",
    "glLinkProgramARB",
    "glUseProgramObjectARB",
    "glValidateProgramARB",
    "glUniform1fARB",
    "glUniform2fARB",
    "glUniform3fARB",
    "glUniform4fARB",
    "glUniform1iARB",
    "glUniform2iARB",
    "glUniform3iARB",
    "glUniform4iARB",
    "glUniform1fvARB",
    "glUniform2fvARB",
    "glUniform3fvARB",
    "glUniform4fvARB",
    "glUniform1ivARB",
    "glUniform2ivARB",
    "glUniform3ivARB",
    "glUniform4ivARB",
    "glUniformMatrix2fvARB",
    "glUniformMatrix3fvARB",
    "glUniformMatrix4fvARB",
    "glGetObjectParameterfvARB",
    "glGetObjectParameterivARB",
    "glGetInfoLogARB",
    "glGetAttachedObjectsARB",
    "glGetUniformLocationARB",
    "glGetActiveUniformARB",
    "glGetUniformfvARB",
    "glGetUniformivARB",
    "glGetShaderSourceARB",
    "glBindAttribLocationARB",
    "glGetActiveAttribARB",
    "glGetAttribLocationARB",
    "glCompressedTexImage3DARB",
    "glCompressedTexSubImage3DARB",
    "glCompressedTexImage1DARB",
    "glCompressedTexSubImage1DARB",
    "glGetCompressedTexImageARB",
];

/// Fonctions d'extension de l'hôte (absentes : `None`, l'appel est ignoré).
#[derive(Default)]
pub struct ExtFns {
    pub glBlendColorEXT: Option<unsafe extern "C" fn(f32, f32, f32, f32)>,
    pub glBlendEquationEXT: Option<unsafe extern "C" fn(u32)>,
    pub glBlendFuncSeparateEXT: Option<unsafe extern "C" fn(u32, u32, u32, u32)>,
    pub glBlendEquationSeparateEXT: Option<unsafe extern "C" fn(u32, u32)>,
    pub glSecondaryColor3fEXT: Option<unsafe extern "C" fn(f32, f32, f32)>,
    pub glSecondaryColor3fvEXT: Option<unsafe extern "C" fn(*const c_void)>,
    pub glSecondaryColor3ubEXT: Option<unsafe extern "C" fn(u8, u8, u8)>,
    pub glSecondaryColor3ubvEXT: Option<unsafe extern "C" fn(*const c_void)>,
    pub glSecondaryColorPointerEXT: Option<unsafe extern "C" fn(i32, u32, i32, *const c_void)>,
    pub glFogCoordfEXT: Option<unsafe extern "C" fn(f32)>,
    pub glFogCoordfvEXT: Option<unsafe extern "C" fn(*const c_void)>,
    pub glFogCoorddEXT: Option<unsafe extern "C" fn(f64)>,
    pub glFogCoorddvEXT: Option<unsafe extern "C" fn(*const c_void)>,
    pub glFogCoordPointerEXT: Option<unsafe extern "C" fn(u32, i32, *const c_void)>,
    pub glCompressedTexImage2DARB: Option<unsafe extern "C" fn(u32, i32, u32, i32, i32, i32, i32, *const c_void)>,
    pub glCompressedTexSubImage2DARB: Option<unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, i32, *const c_void)>,
    pub glTexImage3DEXT: Option<unsafe extern "C" fn(u32, i32, u32, i32, i32, i32, i32, u32, u32, *const c_void)>,
    pub glTexSubImage3DEXT: Option<unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, i32, i32, u32, u32, *const c_void)>,
    pub glActiveStencilFaceEXT: Option<unsafe extern "C" fn(u32)>,
    pub glPointParameteriNV: Option<unsafe extern "C" fn(u32, i32)>,
    pub glSampleCoverageARB: Option<unsafe extern "C" fn(f32, u8)>,
    pub glIsRenderbufferEXT: Option<unsafe extern "C" fn(u32) -> u8>,
    pub glBindRenderbufferEXT: Option<unsafe extern "C" fn(u32, u32)>,
    pub glDeleteRenderbuffersEXT: Option<unsafe extern "C" fn(i32, *const c_void)>,
    pub glGenRenderbuffersEXT: Option<unsafe extern "C" fn(i32, *const c_void)>,
    pub glRenderbufferStorageEXT: Option<unsafe extern "C" fn(u32, u32, i32, i32)>,
    pub glGetRenderbufferParameterivEXT: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glIsFramebufferEXT: Option<unsafe extern "C" fn(u32) -> u8>,
    pub glBindFramebufferEXT: Option<unsafe extern "C" fn(u32, u32)>,
    pub glDeleteFramebuffersEXT: Option<unsafe extern "C" fn(i32, *const c_void)>,
    pub glGenFramebuffersEXT: Option<unsafe extern "C" fn(i32, *const c_void)>,
    pub glCheckFramebufferStatusEXT: Option<unsafe extern "C" fn(u32) -> u32>,
    pub glFramebufferTexture1DEXT: Option<unsafe extern "C" fn(u32, u32, u32, u32, i32)>,
    pub glFramebufferTexture2DEXT: Option<unsafe extern "C" fn(u32, u32, u32, u32, i32)>,
    pub glFramebufferTexture3DEXT: Option<unsafe extern "C" fn(u32, u32, u32, u32, i32, i32)>,
    pub glFramebufferRenderbufferEXT: Option<unsafe extern "C" fn(u32, u32, u32, u32)>,
    pub glGetFramebufferAttachmentParameterivEXT: Option<unsafe extern "C" fn(u32, u32, u32, *const c_void)>,
    pub glGenerateMipmapEXT: Option<unsafe extern "C" fn(u32)>,
    pub glBlitFramebufferEXT: Option<unsafe extern "C" fn(i32, i32, i32, i32, i32, i32, i32, i32, u32, u32)>,
    pub glVertexAttrib1sARB: Option<unsafe extern "C" fn(u32, i16)>,
    pub glVertexAttrib1svARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib1fARB: Option<unsafe extern "C" fn(u32, f32)>,
    pub glVertexAttrib1fvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib1dARB: Option<unsafe extern "C" fn(u32, f64)>,
    pub glVertexAttrib1dvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib2sARB: Option<unsafe extern "C" fn(u32, i16, i16)>,
    pub glVertexAttrib2svARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib2fARB: Option<unsafe extern "C" fn(u32, f32, f32)>,
    pub glVertexAttrib2fvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib2dARB: Option<unsafe extern "C" fn(u32, f64, f64)>,
    pub glVertexAttrib2dvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib3sARB: Option<unsafe extern "C" fn(u32, i16, i16, i16)>,
    pub glVertexAttrib3svARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib3fARB: Option<unsafe extern "C" fn(u32, f32, f32, f32)>,
    pub glVertexAttrib3fvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib3dARB: Option<unsafe extern "C" fn(u32, f64, f64, f64)>,
    pub glVertexAttrib3dvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4sARB: Option<unsafe extern "C" fn(u32, i16, i16, i16, i16)>,
    pub glVertexAttrib4svARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4fARB: Option<unsafe extern "C" fn(u32, f32, f32, f32, f32)>,
    pub glVertexAttrib4fvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4dARB: Option<unsafe extern "C" fn(u32, f64, f64, f64, f64)>,
    pub glVertexAttrib4dvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4bvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4NbvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4ivARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4NivARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4ubvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4NubvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4usvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4NusvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4uivARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4NuivARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4NsvARB: Option<unsafe extern "C" fn(u32, *const c_void)>,
    pub glVertexAttrib4NubARB: Option<unsafe extern "C" fn(u32, u8, u8, u8, u8)>,
    pub glVertexAttribPointerARB: Option<unsafe extern "C" fn(u32, i32, u32, u8, i32, *const c_void)>,
    pub glEnableVertexAttribArrayARB: Option<unsafe extern "C" fn(u32)>,
    pub glDisableVertexAttribArrayARB: Option<unsafe extern "C" fn(u32)>,
    pub glProgramStringARB: Option<unsafe extern "C" fn(u32, u32, i32, *const c_void)>,
    pub glBindProgramARB: Option<unsafe extern "C" fn(u32, u32)>,
    pub glDeleteProgramsARB: Option<unsafe extern "C" fn(i32, *const c_void)>,
    pub glGenProgramsARB: Option<unsafe extern "C" fn(i32, *const c_void)>,
    pub glProgramEnvParameter4dARB: Option<unsafe extern "C" fn(u32, u32, f64, f64, f64, f64)>,
    pub glProgramEnvParameter4dvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glProgramEnvParameter4fARB: Option<unsafe extern "C" fn(u32, u32, f32, f32, f32, f32)>,
    pub glProgramEnvParameter4fvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glProgramLocalParameter4dARB: Option<unsafe extern "C" fn(u32, u32, f64, f64, f64, f64)>,
    pub glProgramLocalParameter4dvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glProgramLocalParameter4fARB: Option<unsafe extern "C" fn(u32, u32, f32, f32, f32, f32)>,
    pub glProgramLocalParameter4fvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glProgramEnvParameters4fvEXT: Option<unsafe extern "C" fn(u32, u32, i32, *const c_void)>,
    pub glProgramLocalParameters4fvEXT: Option<unsafe extern "C" fn(u32, u32, i32, *const c_void)>,
    pub glGetProgramEnvParameterdvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glGetProgramEnvParameterfvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glGetProgramLocalParameterdvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glGetProgramLocalParameterfvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glGetProgramivARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glGetVertexAttribdvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glGetVertexAttribfvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glGetVertexAttribivARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glIsProgramARB: Option<unsafe extern "C" fn(u32) -> u8>,
    pub glShaderSourceARB: Option<unsafe extern "C" fn(u32, i32, *const c_void, *const c_void)>,
    pub glShaderSourceBARE86: Option<unsafe extern "C" fn(u32, i32, *const c_void)>,
    pub glDeleteObjectARB: Option<unsafe extern "C" fn(u32)>,
    pub glGetHandleARB: Option<unsafe extern "C" fn(u32) -> u32>,
    pub glDetachObjectARB: Option<unsafe extern "C" fn(u32, u32)>,
    pub glCreateShaderObjectARB: Option<unsafe extern "C" fn(u32) -> u32>,
    pub glCompileShaderARB: Option<unsafe extern "C" fn(u32)>,
    pub glCreateProgramObjectARB: Option<unsafe extern "C" fn() -> u32>,
    pub glAttachObjectARB: Option<unsafe extern "C" fn(u32, u32)>,
    pub glLinkProgramARB: Option<unsafe extern "C" fn(u32)>,
    pub glUseProgramObjectARB: Option<unsafe extern "C" fn(u32)>,
    pub glValidateProgramARB: Option<unsafe extern "C" fn(u32)>,
    pub glUniform1fARB: Option<unsafe extern "C" fn(i32, f32)>,
    pub glUniform2fARB: Option<unsafe extern "C" fn(i32, f32, f32)>,
    pub glUniform3fARB: Option<unsafe extern "C" fn(i32, f32, f32, f32)>,
    pub glUniform4fARB: Option<unsafe extern "C" fn(i32, f32, f32, f32, f32)>,
    pub glUniform1iARB: Option<unsafe extern "C" fn(i32, i32)>,
    pub glUniform2iARB: Option<unsafe extern "C" fn(i32, i32, i32)>,
    pub glUniform3iARB: Option<unsafe extern "C" fn(i32, i32, i32, i32)>,
    pub glUniform4iARB: Option<unsafe extern "C" fn(i32, i32, i32, i32, i32)>,
    pub glUniform1fvARB: Option<unsafe extern "C" fn(i32, i32, *const c_void)>,
    pub glUniform2fvARB: Option<unsafe extern "C" fn(i32, i32, *const c_void)>,
    pub glUniform3fvARB: Option<unsafe extern "C" fn(i32, i32, *const c_void)>,
    pub glUniform4fvARB: Option<unsafe extern "C" fn(i32, i32, *const c_void)>,
    pub glUniform1ivARB: Option<unsafe extern "C" fn(i32, i32, *const c_void)>,
    pub glUniform2ivARB: Option<unsafe extern "C" fn(i32, i32, *const c_void)>,
    pub glUniform3ivARB: Option<unsafe extern "C" fn(i32, i32, *const c_void)>,
    pub glUniform4ivARB: Option<unsafe extern "C" fn(i32, i32, *const c_void)>,
    pub glUniformMatrix2fvARB: Option<unsafe extern "C" fn(i32, i32, u8, *const c_void)>,
    pub glUniformMatrix3fvARB: Option<unsafe extern "C" fn(i32, i32, u8, *const c_void)>,
    pub glUniformMatrix4fvARB: Option<unsafe extern "C" fn(i32, i32, u8, *const c_void)>,
    pub glGetObjectParameterfvARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glGetObjectParameterivARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glGetInfoLogARB: Option<unsafe extern "C" fn(u32, i32, *const c_void, *const c_void)>,
    pub glGetAttachedObjectsARB: Option<unsafe extern "C" fn(u32, i32, *const c_void, *const c_void)>,
    pub glGetUniformLocationARB: Option<unsafe extern "C" fn(u32, *const c_void) -> i32>,
    pub glGetActiveUniformARB: Option<unsafe extern "C" fn(u32, u32, i32, *const c_void, *const c_void, *const c_void, *const c_void)>,
    pub glGetUniformfvARB: Option<unsafe extern "C" fn(u32, i32, *const c_void)>,
    pub glGetUniformivARB: Option<unsafe extern "C" fn(u32, i32, *const c_void)>,
    pub glGetShaderSourceARB: Option<unsafe extern "C" fn(u32, i32, *const c_void, *const c_void)>,
    pub glBindAttribLocationARB: Option<unsafe extern "C" fn(u32, u32, *const c_void)>,
    pub glGetActiveAttribARB: Option<unsafe extern "C" fn(u32, u32, i32, *const c_void, *const c_void, *const c_void, *const c_void)>,
    pub glGetAttribLocationARB: Option<unsafe extern "C" fn(u32, *const c_void) -> i32>,
    pub glCompressedTexImage3DARB: Option<unsafe extern "C" fn(u32, i32, u32, i32, i32, i32, i32, i32, *const c_void)>,
    pub glCompressedTexSubImage3DARB: Option<unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, i32, i32, u32, i32, *const c_void)>,
    pub glCompressedTexImage1DARB: Option<unsafe extern "C" fn(u32, i32, u32, i32, i32, i32, *const c_void)>,
    pub glCompressedTexSubImage1DARB: Option<unsafe extern "C" fn(u32, i32, i32, i32, u32, i32, *const c_void)>,
    pub glGetCompressedTexImageARB: Option<unsafe extern "C" fn(u32, i32, *const c_void)>,
}

/// Noms essayés chez l'hôte : le nom, puis sans suffixe de fabricant (cœur d'OpenGL).
fn candidates(n: &str) -> Vec<String> {
    let mut v = vec![n.to_string()];
    for s in ["EXT", "ARB", "NV", "INGR"] {
        if let Some(b) = n.strip_suffix(s) { v.push(b.to_string()); }
    }
    v
}

impl ExtFns {
    pub fn load(get: &dyn Fn(&str) -> *const c_void) -> Self {
        let f = |n: &str| candidates(n).iter().map(|c| get(c)).find(|p| !p.is_null());
        let mut s = Self::default();
        // SAFETY: pointeurs rendus par le chargeur d'OpenGL pour ces noms, signatures de glext.h.
        unsafe {
            s.glBlendColorEXT = f("glBlendColorEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glBlendEquationEXT = f("glBlendEquationEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glBlendFuncSeparateEXT = f("glBlendFuncSeparateEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glBlendEquationSeparateEXT = f("glBlendEquationSeparateEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glSecondaryColor3fEXT = f("glSecondaryColor3fEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glSecondaryColor3fvEXT = f("glSecondaryColor3fvEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glSecondaryColor3ubEXT = f("glSecondaryColor3ubEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glSecondaryColor3ubvEXT = f("glSecondaryColor3ubvEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glSecondaryColorPointerEXT = f("glSecondaryColorPointerEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glFogCoordfEXT = f("glFogCoordfEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glFogCoordfvEXT = f("glFogCoordfvEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glFogCoorddEXT = f("glFogCoorddEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glFogCoorddvEXT = f("glFogCoorddvEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glFogCoordPointerEXT = f("glFogCoordPointerEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glCompressedTexImage2DARB = f("glCompressedTexImage2DARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glCompressedTexSubImage2DARB = f("glCompressedTexSubImage2DARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glTexImage3DEXT = f("glTexImage3DEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glTexSubImage3DEXT = f("glTexSubImage3DEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glActiveStencilFaceEXT = f("glActiveStencilFaceEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glPointParameteriNV = f("glPointParameteriNV").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glSampleCoverageARB = f("glSampleCoverageARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glIsRenderbufferEXT = f("glIsRenderbufferEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glBindRenderbufferEXT = f("glBindRenderbufferEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glDeleteRenderbuffersEXT = f("glDeleteRenderbuffersEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGenRenderbuffersEXT = f("glGenRenderbuffersEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glRenderbufferStorageEXT = f("glRenderbufferStorageEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetRenderbufferParameterivEXT = f("glGetRenderbufferParameterivEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glIsFramebufferEXT = f("glIsFramebufferEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glBindFramebufferEXT = f("glBindFramebufferEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glDeleteFramebuffersEXT = f("glDeleteFramebuffersEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGenFramebuffersEXT = f("glGenFramebuffersEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glCheckFramebufferStatusEXT = f("glCheckFramebufferStatusEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glFramebufferTexture1DEXT = f("glFramebufferTexture1DEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glFramebufferTexture2DEXT = f("glFramebufferTexture2DEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glFramebufferTexture3DEXT = f("glFramebufferTexture3DEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glFramebufferRenderbufferEXT = f("glFramebufferRenderbufferEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetFramebufferAttachmentParameterivEXT = f("glGetFramebufferAttachmentParameterivEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGenerateMipmapEXT = f("glGenerateMipmapEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glBlitFramebufferEXT = f("glBlitFramebufferEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib1sARB = f("glVertexAttrib1sARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib1svARB = f("glVertexAttrib1svARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib1fARB = f("glVertexAttrib1fARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib1fvARB = f("glVertexAttrib1fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib1dARB = f("glVertexAttrib1dARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib1dvARB = f("glVertexAttrib1dvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib2sARB = f("glVertexAttrib2sARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib2svARB = f("glVertexAttrib2svARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib2fARB = f("glVertexAttrib2fARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib2fvARB = f("glVertexAttrib2fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib2dARB = f("glVertexAttrib2dARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib2dvARB = f("glVertexAttrib2dvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib3sARB = f("glVertexAttrib3sARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib3svARB = f("glVertexAttrib3svARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib3fARB = f("glVertexAttrib3fARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib3fvARB = f("glVertexAttrib3fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib3dARB = f("glVertexAttrib3dARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib3dvARB = f("glVertexAttrib3dvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4sARB = f("glVertexAttrib4sARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4svARB = f("glVertexAttrib4svARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4fARB = f("glVertexAttrib4fARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4fvARB = f("glVertexAttrib4fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4dARB = f("glVertexAttrib4dARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4dvARB = f("glVertexAttrib4dvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4bvARB = f("glVertexAttrib4bvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4NbvARB = f("glVertexAttrib4NbvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4ivARB = f("glVertexAttrib4ivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4NivARB = f("glVertexAttrib4NivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4ubvARB = f("glVertexAttrib4ubvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4NubvARB = f("glVertexAttrib4NubvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4usvARB = f("glVertexAttrib4usvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4NusvARB = f("glVertexAttrib4NusvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4uivARB = f("glVertexAttrib4uivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4NuivARB = f("glVertexAttrib4NuivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4NsvARB = f("glVertexAttrib4NsvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttrib4NubARB = f("glVertexAttrib4NubARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glVertexAttribPointerARB = f("glVertexAttribPointerARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glEnableVertexAttribArrayARB = f("glEnableVertexAttribArrayARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glDisableVertexAttribArrayARB = f("glDisableVertexAttribArrayARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramStringARB = f("glProgramStringARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glBindProgramARB = f("glBindProgramARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glDeleteProgramsARB = f("glDeleteProgramsARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGenProgramsARB = f("glGenProgramsARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramEnvParameter4dARB = f("glProgramEnvParameter4dARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramEnvParameter4dvARB = f("glProgramEnvParameter4dvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramEnvParameter4fARB = f("glProgramEnvParameter4fARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramEnvParameter4fvARB = f("glProgramEnvParameter4fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramLocalParameter4dARB = f("glProgramLocalParameter4dARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramLocalParameter4dvARB = f("glProgramLocalParameter4dvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramLocalParameter4fARB = f("glProgramLocalParameter4fARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramLocalParameter4fvARB = f("glProgramLocalParameter4fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramEnvParameters4fvEXT = f("glProgramEnvParameters4fvEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glProgramLocalParameters4fvEXT = f("glProgramLocalParameters4fvEXT").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetProgramEnvParameterdvARB = f("glGetProgramEnvParameterdvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetProgramEnvParameterfvARB = f("glGetProgramEnvParameterfvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetProgramLocalParameterdvARB = f("glGetProgramLocalParameterdvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetProgramLocalParameterfvARB = f("glGetProgramLocalParameterfvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetProgramivARB = f("glGetProgramivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetVertexAttribdvARB = f("glGetVertexAttribdvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetVertexAttribfvARB = f("glGetVertexAttribfvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetVertexAttribivARB = f("glGetVertexAttribivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glIsProgramARB = f("glIsProgramARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glShaderSourceARB = f("glShaderSourceARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glShaderSourceBARE86 = f("glShaderSourceBARE86").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glDeleteObjectARB = f("glDeleteObjectARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetHandleARB = f("glGetHandleARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glDetachObjectARB = f("glDetachObjectARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glCreateShaderObjectARB = f("glCreateShaderObjectARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glCompileShaderARB = f("glCompileShaderARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glCreateProgramObjectARB = f("glCreateProgramObjectARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glAttachObjectARB = f("glAttachObjectARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glLinkProgramARB = f("glLinkProgramARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUseProgramObjectARB = f("glUseProgramObjectARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glValidateProgramARB = f("glValidateProgramARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform1fARB = f("glUniform1fARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform2fARB = f("glUniform2fARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform3fARB = f("glUniform3fARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform4fARB = f("glUniform4fARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform1iARB = f("glUniform1iARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform2iARB = f("glUniform2iARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform3iARB = f("glUniform3iARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform4iARB = f("glUniform4iARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform1fvARB = f("glUniform1fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform2fvARB = f("glUniform2fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform3fvARB = f("glUniform3fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform4fvARB = f("glUniform4fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform1ivARB = f("glUniform1ivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform2ivARB = f("glUniform2ivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform3ivARB = f("glUniform3ivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniform4ivARB = f("glUniform4ivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniformMatrix2fvARB = f("glUniformMatrix2fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniformMatrix3fvARB = f("glUniformMatrix3fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glUniformMatrix4fvARB = f("glUniformMatrix4fvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetObjectParameterfvARB = f("glGetObjectParameterfvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetObjectParameterivARB = f("glGetObjectParameterivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetInfoLogARB = f("glGetInfoLogARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetAttachedObjectsARB = f("glGetAttachedObjectsARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetUniformLocationARB = f("glGetUniformLocationARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetActiveUniformARB = f("glGetActiveUniformARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetUniformfvARB = f("glGetUniformfvARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetUniformivARB = f("glGetUniformivARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetShaderSourceARB = f("glGetShaderSourceARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glBindAttribLocationARB = f("glBindAttribLocationARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetActiveAttribARB = f("glGetActiveAttribARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetAttribLocationARB = f("glGetAttribLocationARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glCompressedTexImage3DARB = f("glCompressedTexImage3DARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glCompressedTexSubImage3DARB = f("glCompressedTexSubImage3DARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glCompressedTexImage1DARB = f("glCompressedTexImage1DARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glCompressedTexSubImage1DARB = f("glCompressedTexSubImage1DARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
            s.glGetCompressedTexImageARB = f("glGetCompressedTexImageARB").map(|p| std::mem::transmute::<*const c_void, _>(p));
        }
        s
    }

    /// Rejoue une fonction d'extension ; `None` pour celles écrites à la main (`host`).
    ///
    /// # Safety
    /// Contexte OpenGL de ces fonctions courant ; `read`/`write` accèdent à la mémoire de l'invité.
    pub unsafe fn call(&self, op: u16, a: &[u32], read: &mut dyn FnMut(u32, &mut [u8]), write: &mut dyn FnMut(u32, &[u8])) -> Option<u32> {
        let w = |k: usize| a.get(k).copied().unwrap_or(0);
        let _ = (&read, &write, &w);
        // SAFETY: arguments décodés selon glext.h ; tableaux copiés localement à la taille annoncée.
        unsafe {
            match op {
                x if x == opx::glBlendColorEXT => { let Some(fp) = self.glBlendColorEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_red = f32::from_bits(w(k)); k += 1; let p_green = f32::from_bits(w(k)); k += 1; let p_blue = f32::from_bits(w(k)); k += 1; let p_alpha = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_red, p_green, p_blue, p_alpha); Some(0) }
                x if x == opx::glBlendEquationEXT => { let Some(fp) = self.glBlendEquationEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_mode = w(k); k += 1; let _ = k; (fp)(p_mode); Some(0) }
                x if x == opx::glBlendFuncSeparateEXT => { let Some(fp) = self.glBlendFuncSeparateEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_sfactorRGB = w(k); k += 1; let p_dfactorRGB = w(k); k += 1; let p_sfactorAlpha = w(k); k += 1; let p_dfactorAlpha = w(k); k += 1; let _ = k; (fp)(p_sfactorRGB, p_dfactorRGB, p_sfactorAlpha, p_dfactorAlpha); Some(0) }
                x if x == opx::glBlendEquationSeparateEXT => { let Some(fp) = self.glBlendEquationSeparateEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_modeRGB = w(k); k += 1; let p_modeAlpha = w(k); k += 1; let _ = k; (fp)(p_modeRGB, p_modeAlpha); Some(0) }
                x if x == opx::glSecondaryColor3fEXT => { let Some(fp) = self.glSecondaryColor3fEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_red = f32::from_bits(w(k)); k += 1; let p_green = f32::from_bits(w(k)); k += 1; let p_blue = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_red, p_green, p_blue); Some(0) }
                x if x == opx::glSecondaryColor3fvEXT => { let Some(fp) = self.glSecondaryColor3fvEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glSecondaryColor3ubEXT => { let Some(fp) = self.glSecondaryColor3ubEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_red = w(k) as u8; k += 1; let p_green = w(k) as u8; k += 1; let p_blue = w(k) as u8; k += 1; let _ = k; (fp)(p_red, p_green, p_blue); Some(0) }
                x if x == opx::glSecondaryColor3ubvEXT => { let Some(fp) = self.glSecondaryColor3ubvEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glFogCoordfEXT => { let Some(fp) = self.glFogCoordfEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_coord = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_coord); Some(0) }
                x if x == opx::glFogCoordfvEXT => { let Some(fp) = self.glFogCoordfvEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let coord_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(if coord_v.is_empty() { std::ptr::null() } else { coord_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glFogCoorddEXT => { let Some(fp) = self.glFogCoorddEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_coord = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let _ = k; (fp)(p_coord); Some(0) }
                x if x == opx::glFogCoorddvEXT => { let Some(fp) = self.glFogCoorddvEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let coord_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(if coord_v.is_empty() { std::ptr::null() } else { coord_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glCompressedTexImage2DARB => { let Some(fp) = self.glCompressedTexImage2DARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_level = w(k) as i32; k += 1; let p_internalformat = w(k); k += 1; let p_width = w(k) as i32; k += 1; let p_height = w(k) as i32; k += 1; let p_border = w(k) as i32; k += 1; let p_imageSize = w(k) as i32; k += 1; let data_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_level, p_internalformat, p_width, p_height, p_border, p_imageSize, if data_v.is_empty() { std::ptr::null() } else { data_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glCompressedTexSubImage2DARB => { let Some(fp) = self.glCompressedTexSubImage2DARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_level = w(k) as i32; k += 1; let p_xoffset = w(k) as i32; k += 1; let p_yoffset = w(k) as i32; k += 1; let p_width = w(k) as i32; k += 1; let p_height = w(k) as i32; k += 1; let p_format = w(k); k += 1; let p_imageSize = w(k) as i32; k += 1; let data_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_level, p_xoffset, p_yoffset, p_width, p_height, p_format, p_imageSize, if data_v.is_empty() { std::ptr::null() } else { data_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glTexImage3DEXT => { let Some(fp) = self.glTexImage3DEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_level = w(k) as i32; k += 1; let p_internalformat = w(k); k += 1; let p_width = w(k) as i32; k += 1; let p_height = w(k) as i32; k += 1; let p_depth = w(k) as i32; k += 1; let p_border = w(k) as i32; k += 1; let p_format = w(k); k += 1; let p_type = w(k); k += 1; let pixels_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_level, p_internalformat, p_width, p_height, p_depth, p_border, p_format, p_type, if pixels_v.is_empty() { std::ptr::null() } else { pixels_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glTexSubImage3DEXT => { let Some(fp) = self.glTexSubImage3DEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_level = w(k) as i32; k += 1; let p_xoffset = w(k) as i32; k += 1; let p_yoffset = w(k) as i32; k += 1; let p_zoffset = w(k) as i32; k += 1; let p_width = w(k) as i32; k += 1; let p_height = w(k) as i32; k += 1; let p_depth = w(k) as i32; k += 1; let p_format = w(k); k += 1; let p_type = w(k); k += 1; let pixels_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_level, p_xoffset, p_yoffset, p_zoffset, p_width, p_height, p_depth, p_format, p_type, if pixels_v.is_empty() { std::ptr::null() } else { pixels_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glActiveStencilFaceEXT => { let Some(fp) = self.glActiveStencilFaceEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_face = w(k); k += 1; let _ = k; (fp)(p_face); Some(0) }
                x if x == opx::glPointParameteriNV => { let Some(fp) = self.glPointParameteriNV else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_pname = w(k); k += 1; let p_param = w(k) as i32; k += 1; let _ = k; (fp)(p_pname, p_param); Some(0) }
                x if x == opx::glSampleCoverageARB => { let Some(fp) = self.glSampleCoverageARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_value = f32::from_bits(w(k)); k += 1; let p_invert = w(k) as u8; k += 1; let _ = k; (fp)(p_value, p_invert); Some(0) }
                x if x == opx::glIsRenderbufferEXT => { let Some(fp) = self.glIsRenderbufferEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_renderbuffer = w(k); k += 1; let _ = k; let r = (fp)(p_renderbuffer); Some(u32::from(r)) }
                x if x == opx::glBindRenderbufferEXT => { let Some(fp) = self.glBindRenderbufferEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_renderbuffer = w(k); k += 1; let _ = k; (fp)(p_target, p_renderbuffer); Some(0) }
                x if x == opx::glDeleteRenderbuffersEXT => { let Some(fp) = self.glDeleteRenderbuffersEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_n = w(k) as i32; k += 1; let renderbuffers_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_n, if renderbuffers_v.is_empty() { std::ptr::null() } else { renderbuffers_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glGenRenderbuffersEXT => { let Some(fp) = self.glGenRenderbuffersEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_n = w(k) as i32; k += 1; let renderbuffers_at = w(k); k += 1; let mut renderbuffers_out = vec![0u8; (((p_n as i64)).max(0) as usize) * 4]; let _ = k; (fp)(p_n, renderbuffers_out.as_mut_ptr().cast::<c_void>().cast_const()); if renderbuffers_at != 0 { write(renderbuffers_at, &renderbuffers_out); } Some(0) }
                x if x == opx::glRenderbufferStorageEXT => { let Some(fp) = self.glRenderbufferStorageEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_internalformat = w(k); k += 1; let p_width = w(k) as i32; k += 1; let p_height = w(k) as i32; k += 1; let _ = k; (fp)(p_target, p_internalformat, p_width, p_height); Some(0) }
                x if x == opx::glGetRenderbufferParameterivEXT => { let Some(fp) = self.glGetRenderbufferParameterivEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_pname = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((1).max(0) as usize) * 4]; let _ = k; (fp)(p_target, p_pname, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glIsFramebufferEXT => { let Some(fp) = self.glIsFramebufferEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_framebuffer = w(k); k += 1; let _ = k; let r = (fp)(p_framebuffer); Some(u32::from(r)) }
                x if x == opx::glDeleteFramebuffersEXT => { let Some(fp) = self.glDeleteFramebuffersEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_n = w(k) as i32; k += 1; let framebuffers_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_n, if framebuffers_v.is_empty() { std::ptr::null() } else { framebuffers_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glGenFramebuffersEXT => { let Some(fp) = self.glGenFramebuffersEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_n = w(k) as i32; k += 1; let framebuffers_at = w(k); k += 1; let mut framebuffers_out = vec![0u8; (((p_n as i64)).max(0) as usize) * 4]; let _ = k; (fp)(p_n, framebuffers_out.as_mut_ptr().cast::<c_void>().cast_const()); if framebuffers_at != 0 { write(framebuffers_at, &framebuffers_out); } Some(0) }
                x if x == opx::glCheckFramebufferStatusEXT => { let Some(fp) = self.glCheckFramebufferStatusEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let _ = k; let r = (fp)(p_target); Some(r as u32) }
                x if x == opx::glFramebufferTexture1DEXT => { let Some(fp) = self.glFramebufferTexture1DEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_attachment = w(k); k += 1; let p_textarget = w(k); k += 1; let p_texture = w(k); k += 1; let p_level = w(k) as i32; k += 1; let _ = k; (fp)(p_target, p_attachment, p_textarget, p_texture, p_level); Some(0) }
                x if x == opx::glFramebufferTexture2DEXT => { let Some(fp) = self.glFramebufferTexture2DEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_attachment = w(k); k += 1; let p_textarget = w(k); k += 1; let p_texture = w(k); k += 1; let p_level = w(k) as i32; k += 1; let _ = k; (fp)(p_target, p_attachment, p_textarget, p_texture, p_level); Some(0) }
                x if x == opx::glFramebufferTexture3DEXT => { let Some(fp) = self.glFramebufferTexture3DEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_attachment = w(k); k += 1; let p_textarget = w(k); k += 1; let p_texture = w(k); k += 1; let p_level = w(k) as i32; k += 1; let p_zoffset = w(k) as i32; k += 1; let _ = k; (fp)(p_target, p_attachment, p_textarget, p_texture, p_level, p_zoffset); Some(0) }
                x if x == opx::glFramebufferRenderbufferEXT => { let Some(fp) = self.glFramebufferRenderbufferEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_attachment = w(k); k += 1; let p_renderbuffertarget = w(k); k += 1; let p_renderbuffer = w(k); k += 1; let _ = k; (fp)(p_target, p_attachment, p_renderbuffertarget, p_renderbuffer); Some(0) }
                x if x == opx::glGetFramebufferAttachmentParameterivEXT => { let Some(fp) = self.glGetFramebufferAttachmentParameterivEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_attachment = w(k); k += 1; let p_pname = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((1).max(0) as usize) * 4]; let _ = k; (fp)(p_target, p_attachment, p_pname, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGenerateMipmapEXT => { let Some(fp) = self.glGenerateMipmapEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let _ = k; (fp)(p_target); Some(0) }
                x if x == opx::glBlitFramebufferEXT => { let Some(fp) = self.glBlitFramebufferEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_srcX0 = w(k) as i32; k += 1; let p_srcY0 = w(k) as i32; k += 1; let p_srcX1 = w(k) as i32; k += 1; let p_srcY1 = w(k) as i32; k += 1; let p_dstX0 = w(k) as i32; k += 1; let p_dstY0 = w(k) as i32; k += 1; let p_dstX1 = w(k) as i32; k += 1; let p_dstY1 = w(k) as i32; k += 1; let p_mask = w(k); k += 1; let p_filter = w(k); k += 1; let _ = k; (fp)(p_srcX0, p_srcY0, p_srcX1, p_srcY1, p_dstX0, p_dstY0, p_dstX1, p_dstY1, p_mask, p_filter); Some(0) }
                x if x == opx::glVertexAttrib1sARB => { let Some(fp) = self.glVertexAttrib1sARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = w(k) as i16; k += 1; let _ = k; (fp)(p_index, p_x); Some(0) }
                x if x == opx::glVertexAttrib1svARB => { let Some(fp) = self.glVertexAttrib1svARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib1fARB => { let Some(fp) = self.glVertexAttrib1fARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_index, p_x); Some(0) }
                x if x == opx::glVertexAttrib1fvARB => { let Some(fp) = self.glVertexAttrib1fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib1dARB => { let Some(fp) = self.glVertexAttrib1dARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let _ = k; (fp)(p_index, p_x); Some(0) }
                x if x == opx::glVertexAttrib1dvARB => { let Some(fp) = self.glVertexAttrib1dvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib2sARB => { let Some(fp) = self.glVertexAttrib2sARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = w(k) as i16; k += 1; let p_y = w(k) as i16; k += 1; let _ = k; (fp)(p_index, p_x, p_y); Some(0) }
                x if x == opx::glVertexAttrib2svARB => { let Some(fp) = self.glVertexAttrib2svARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib2fARB => { let Some(fp) = self.glVertexAttrib2fARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = f32::from_bits(w(k)); k += 1; let p_y = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_index, p_x, p_y); Some(0) }
                x if x == opx::glVertexAttrib2fvARB => { let Some(fp) = self.glVertexAttrib2fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib2dARB => { let Some(fp) = self.glVertexAttrib2dARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_y = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let _ = k; (fp)(p_index, p_x, p_y); Some(0) }
                x if x == opx::glVertexAttrib2dvARB => { let Some(fp) = self.glVertexAttrib2dvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib3sARB => { let Some(fp) = self.glVertexAttrib3sARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = w(k) as i16; k += 1; let p_y = w(k) as i16; k += 1; let p_z = w(k) as i16; k += 1; let _ = k; (fp)(p_index, p_x, p_y, p_z); Some(0) }
                x if x == opx::glVertexAttrib3svARB => { let Some(fp) = self.glVertexAttrib3svARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib3fARB => { let Some(fp) = self.glVertexAttrib3fARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = f32::from_bits(w(k)); k += 1; let p_y = f32::from_bits(w(k)); k += 1; let p_z = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_index, p_x, p_y, p_z); Some(0) }
                x if x == opx::glVertexAttrib3fvARB => { let Some(fp) = self.glVertexAttrib3fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib3dARB => { let Some(fp) = self.glVertexAttrib3dARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_y = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_z = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let _ = k; (fp)(p_index, p_x, p_y, p_z); Some(0) }
                x if x == opx::glVertexAttrib3dvARB => { let Some(fp) = self.glVertexAttrib3dvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4sARB => { let Some(fp) = self.glVertexAttrib4sARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = w(k) as i16; k += 1; let p_y = w(k) as i16; k += 1; let p_z = w(k) as i16; k += 1; let p_w = w(k) as i16; k += 1; let _ = k; (fp)(p_index, p_x, p_y, p_z, p_w); Some(0) }
                x if x == opx::glVertexAttrib4svARB => { let Some(fp) = self.glVertexAttrib4svARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4fARB => { let Some(fp) = self.glVertexAttrib4fARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = f32::from_bits(w(k)); k += 1; let p_y = f32::from_bits(w(k)); k += 1; let p_z = f32::from_bits(w(k)); k += 1; let p_w = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_index, p_x, p_y, p_z, p_w); Some(0) }
                x if x == opx::glVertexAttrib4fvARB => { let Some(fp) = self.glVertexAttrib4fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4dARB => { let Some(fp) = self.glVertexAttrib4dARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_y = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_z = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_w = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let _ = k; (fp)(p_index, p_x, p_y, p_z, p_w); Some(0) }
                x if x == opx::glVertexAttrib4dvARB => { let Some(fp) = self.glVertexAttrib4dvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4bvARB => { let Some(fp) = self.glVertexAttrib4bvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4NbvARB => { let Some(fp) = self.glVertexAttrib4NbvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4ivARB => { let Some(fp) = self.glVertexAttrib4ivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4NivARB => { let Some(fp) = self.glVertexAttrib4NivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4ubvARB => { let Some(fp) = self.glVertexAttrib4ubvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4NubvARB => { let Some(fp) = self.glVertexAttrib4NubvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4usvARB => { let Some(fp) = self.glVertexAttrib4usvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4NusvARB => { let Some(fp) = self.glVertexAttrib4NusvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4uivARB => { let Some(fp) = self.glVertexAttrib4uivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4NuivARB => { let Some(fp) = self.glVertexAttrib4NuivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4NsvARB => { let Some(fp) = self.glVertexAttrib4NsvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let v_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_index, if v_v.is_empty() { std::ptr::null() } else { v_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glVertexAttrib4NubARB => { let Some(fp) = self.glVertexAttrib4NubARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_x = w(k) as u8; k += 1; let p_y = w(k) as u8; k += 1; let p_z = w(k) as u8; k += 1; let p_w = w(k) as u8; k += 1; let _ = k; (fp)(p_index, p_x, p_y, p_z, p_w); Some(0) }
                x if x == opx::glProgramStringARB => { let Some(fp) = self.glProgramStringARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_format = w(k); k += 1; let p_len = w(k) as i32; k += 1; let string_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_format, p_len, if string_v.is_empty() { std::ptr::null() } else { string_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glBindProgramARB => { let Some(fp) = self.glBindProgramARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_program = w(k); k += 1; let _ = k; (fp)(p_target, p_program); Some(0) }
                x if x == opx::glDeleteProgramsARB => { let Some(fp) = self.glDeleteProgramsARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_n = w(k) as i32; k += 1; let programs_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_n, if programs_v.is_empty() { std::ptr::null() } else { programs_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glGenProgramsARB => { let Some(fp) = self.glGenProgramsARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_n = w(k) as i32; k += 1; let programs_at = w(k); k += 1; let mut programs_out = vec![0u8; (((p_n as i64)).max(0) as usize) * 4]; let _ = k; (fp)(p_n, programs_out.as_mut_ptr().cast::<c_void>().cast_const()); if programs_at != 0 { write(programs_at, &programs_out); } Some(0) }
                x if x == opx::glProgramEnvParameter4dARB => { let Some(fp) = self.glProgramEnvParameter4dARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let p_x = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_y = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_z = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_w = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let _ = k; (fp)(p_target, p_index, p_x, p_y, p_z, p_w); Some(0) }
                x if x == opx::glProgramEnvParameter4dvARB => { let Some(fp) = self.glProgramEnvParameter4dvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let params_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_index, if params_v.is_empty() { std::ptr::null() } else { params_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glProgramEnvParameter4fARB => { let Some(fp) = self.glProgramEnvParameter4fARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let p_x = f32::from_bits(w(k)); k += 1; let p_y = f32::from_bits(w(k)); k += 1; let p_z = f32::from_bits(w(k)); k += 1; let p_w = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_target, p_index, p_x, p_y, p_z, p_w); Some(0) }
                x if x == opx::glProgramEnvParameter4fvARB => { let Some(fp) = self.glProgramEnvParameter4fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let params_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_index, if params_v.is_empty() { std::ptr::null() } else { params_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glProgramLocalParameter4dARB => { let Some(fp) = self.glProgramLocalParameter4dARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let p_x = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_y = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_z = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let p_w = f64::from_bits(u64::from(w(k)) | u64::from(w(k + 1)) << 32); k += 2; let _ = k; (fp)(p_target, p_index, p_x, p_y, p_z, p_w); Some(0) }
                x if x == opx::glProgramLocalParameter4dvARB => { let Some(fp) = self.glProgramLocalParameter4dvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let params_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_index, if params_v.is_empty() { std::ptr::null() } else { params_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glProgramLocalParameter4fARB => { let Some(fp) = self.glProgramLocalParameter4fARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let p_x = f32::from_bits(w(k)); k += 1; let p_y = f32::from_bits(w(k)); k += 1; let p_z = f32::from_bits(w(k)); k += 1; let p_w = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_target, p_index, p_x, p_y, p_z, p_w); Some(0) }
                x if x == opx::glProgramLocalParameter4fvARB => { let Some(fp) = self.glProgramLocalParameter4fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let params_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_index, if params_v.is_empty() { std::ptr::null() } else { params_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glProgramEnvParameters4fvEXT => { let Some(fp) = self.glProgramEnvParameters4fvEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let p_count = w(k) as i32; k += 1; let params_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_index, p_count, if params_v.is_empty() { std::ptr::null() } else { params_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glProgramLocalParameters4fvEXT => { let Some(fp) = self.glProgramLocalParameters4fvEXT else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let p_count = w(k) as i32; k += 1; let params_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_index, p_count, if params_v.is_empty() { std::ptr::null() } else { params_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glGetProgramEnvParameterdvARB => { let Some(fp) = self.glGetProgramEnvParameterdvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((4).max(0) as usize) * 8]; let _ = k; (fp)(p_target, p_index, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetProgramEnvParameterfvARB => { let Some(fp) = self.glGetProgramEnvParameterfvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((4).max(0) as usize) * 4]; let _ = k; (fp)(p_target, p_index, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetProgramLocalParameterdvARB => { let Some(fp) = self.glGetProgramLocalParameterdvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((4).max(0) as usize) * 8]; let _ = k; (fp)(p_target, p_index, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetProgramLocalParameterfvARB => { let Some(fp) = self.glGetProgramLocalParameterfvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_index = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((4).max(0) as usize) * 4]; let _ = k; (fp)(p_target, p_index, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetProgramivARB => { let Some(fp) = self.glGetProgramivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_pname = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((1).max(0) as usize) * 4]; let _ = k; (fp)(p_target, p_pname, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetVertexAttribdvARB => { let Some(fp) = self.glGetVertexAttribdvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_pname = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((4).max(0) as usize) * 8]; let _ = k; (fp)(p_index, p_pname, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetVertexAttribfvARB => { let Some(fp) = self.glGetVertexAttribfvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_pname = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((4).max(0) as usize) * 4]; let _ = k; (fp)(p_index, p_pname, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetVertexAttribivARB => { let Some(fp) = self.glGetVertexAttribivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_index = w(k); k += 1; let p_pname = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((4).max(0) as usize) * 4]; let _ = k; (fp)(p_index, p_pname, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glIsProgramARB => { let Some(fp) = self.glIsProgramARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_program = w(k); k += 1; let _ = k; let r = (fp)(p_program); Some(u32::from(r)) }
                x if x == opx::glDeleteObjectARB => { let Some(fp) = self.glDeleteObjectARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_obj = w(k); k += 1; let _ = k; (fp)(p_obj); Some(0) }
                x if x == opx::glGetHandleARB => { let Some(fp) = self.glGetHandleARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_pname = w(k); k += 1; let _ = k; let r = (fp)(p_pname); Some(r as u32) }
                x if x == opx::glDetachObjectARB => { let Some(fp) = self.glDetachObjectARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_containerObj = w(k); k += 1; let p_attachedObj = w(k); k += 1; let _ = k; (fp)(p_containerObj, p_attachedObj); Some(0) }
                x if x == opx::glCreateShaderObjectARB => { let Some(fp) = self.glCreateShaderObjectARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_shaderType = w(k); k += 1; let _ = k; let r = (fp)(p_shaderType); Some(r as u32) }
                x if x == opx::glCompileShaderARB => { let Some(fp) = self.glCompileShaderARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_shaderObj = w(k); k += 1; let _ = k; (fp)(p_shaderObj); Some(0) }
                x if x == opx::glCreateProgramObjectARB => { let Some(fp) = self.glCreateProgramObjectARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let _ = k; let r = (fp)(); Some(r as u32) }
                x if x == opx::glAttachObjectARB => { let Some(fp) = self.glAttachObjectARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_containerObj = w(k); k += 1; let p_obj = w(k); k += 1; let _ = k; (fp)(p_containerObj, p_obj); Some(0) }
                x if x == opx::glLinkProgramARB => { let Some(fp) = self.glLinkProgramARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_programObj = w(k); k += 1; let _ = k; (fp)(p_programObj); Some(0) }
                x if x == opx::glUseProgramObjectARB => { let Some(fp) = self.glUseProgramObjectARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_programObj = w(k); k += 1; let _ = k; (fp)(p_programObj); Some(0) }
                x if x == opx::glValidateProgramARB => { let Some(fp) = self.glValidateProgramARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_programObj = w(k); k += 1; let _ = k; (fp)(p_programObj); Some(0) }
                x if x == opx::glUniform1fARB => { let Some(fp) = self.glUniform1fARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_v0 = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_location, p_v0); Some(0) }
                x if x == opx::glUniform2fARB => { let Some(fp) = self.glUniform2fARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_v0 = f32::from_bits(w(k)); k += 1; let p_v1 = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_location, p_v0, p_v1); Some(0) }
                x if x == opx::glUniform3fARB => { let Some(fp) = self.glUniform3fARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_v0 = f32::from_bits(w(k)); k += 1; let p_v1 = f32::from_bits(w(k)); k += 1; let p_v2 = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_location, p_v0, p_v1, p_v2); Some(0) }
                x if x == opx::glUniform4fARB => { let Some(fp) = self.glUniform4fARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_v0 = f32::from_bits(w(k)); k += 1; let p_v1 = f32::from_bits(w(k)); k += 1; let p_v2 = f32::from_bits(w(k)); k += 1; let p_v3 = f32::from_bits(w(k)); k += 1; let _ = k; (fp)(p_location, p_v0, p_v1, p_v2, p_v3); Some(0) }
                x if x == opx::glUniform1iARB => { let Some(fp) = self.glUniform1iARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_v0 = w(k) as i32; k += 1; let _ = k; (fp)(p_location, p_v0); Some(0) }
                x if x == opx::glUniform2iARB => { let Some(fp) = self.glUniform2iARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_v0 = w(k) as i32; k += 1; let p_v1 = w(k) as i32; k += 1; let _ = k; (fp)(p_location, p_v0, p_v1); Some(0) }
                x if x == opx::glUniform3iARB => { let Some(fp) = self.glUniform3iARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_v0 = w(k) as i32; k += 1; let p_v1 = w(k) as i32; k += 1; let p_v2 = w(k) as i32; k += 1; let _ = k; (fp)(p_location, p_v0, p_v1, p_v2); Some(0) }
                x if x == opx::glUniform4iARB => { let Some(fp) = self.glUniform4iARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_v0 = w(k) as i32; k += 1; let p_v1 = w(k) as i32; k += 1; let p_v2 = w(k) as i32; k += 1; let p_v3 = w(k) as i32; k += 1; let _ = k; (fp)(p_location, p_v0, p_v1, p_v2, p_v3); Some(0) }
                x if x == opx::glUniform1fvARB => { let Some(fp) = self.glUniform1fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glUniform2fvARB => { let Some(fp) = self.glUniform2fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glUniform3fvARB => { let Some(fp) = self.glUniform3fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glUniform4fvARB => { let Some(fp) = self.glUniform4fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glUniform1ivARB => { let Some(fp) = self.glUniform1ivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glUniform2ivARB => { let Some(fp) = self.glUniform2ivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glUniform3ivARB => { let Some(fp) = self.glUniform3ivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glUniform4ivARB => { let Some(fp) = self.glUniform4ivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glUniformMatrix2fvARB => { let Some(fp) = self.glUniformMatrix2fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let p_transpose = w(k) as u8; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, p_transpose, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glUniformMatrix3fvARB => { let Some(fp) = self.glUniformMatrix3fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let p_transpose = w(k) as u8; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, p_transpose, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glUniformMatrix4fvARB => { let Some(fp) = self.glUniformMatrix4fvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_location = w(k) as i32; k += 1; let p_count = w(k) as i32; k += 1; let p_transpose = w(k) as u8; k += 1; let value_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_location, p_count, p_transpose, if value_v.is_empty() { std::ptr::null() } else { value_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glGetObjectParameterfvARB => { let Some(fp) = self.glGetObjectParameterfvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_obj = w(k); k += 1; let p_pname = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((1).max(0) as usize) * 4]; let _ = k; (fp)(p_obj, p_pname, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetObjectParameterivARB => { let Some(fp) = self.glGetObjectParameterivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_obj = w(k); k += 1; let p_pname = w(k); k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((1).max(0) as usize) * 4]; let _ = k; (fp)(p_obj, p_pname, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetInfoLogARB => { let Some(fp) = self.glGetInfoLogARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_obj = w(k); k += 1; let p_maxLength = w(k) as i32; k += 1; let length_at = w(k); k += 1; let infoLog_at = w(k); k += 1; let mut length_out = vec![0u8; ((1).max(0) as usize) * 4]; let mut infoLog_out = vec![0u8; (((p_maxLength as i64)).max(0) as usize) * 1]; let _ = k; (fp)(p_obj, p_maxLength, length_out.as_mut_ptr().cast::<c_void>().cast_const(), infoLog_out.as_mut_ptr().cast::<c_void>().cast_const()); if length_at != 0 { write(length_at, &length_out); } if infoLog_at != 0 { write(infoLog_at, &infoLog_out); } Some(0) }
                x if x == opx::glGetAttachedObjectsARB => { let Some(fp) = self.glGetAttachedObjectsARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_containerObj = w(k); k += 1; let p_maxCount = w(k) as i32; k += 1; let count_at = w(k); k += 1; let obj_at = w(k); k += 1; let mut count_out = vec![0u8; ((1).max(0) as usize) * 4]; let mut obj_out = vec![0u8; (((p_maxCount as i64)).max(0) as usize) * 4]; let _ = k; (fp)(p_containerObj, p_maxCount, count_out.as_mut_ptr().cast::<c_void>().cast_const(), obj_out.as_mut_ptr().cast::<c_void>().cast_const()); if count_at != 0 { write(count_at, &count_out); } if obj_at != 0 { write(obj_at, &obj_out); } Some(0) }
                x if x == opx::glGetUniformLocationARB => { let Some(fp) = self.glGetUniformLocationARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_programObj = w(k); k += 1; let name_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; let r = (fp)(p_programObj, if name_v.is_empty() { std::ptr::null() } else { name_v.as_ptr().cast::<c_void>() }); Some(r as u32) }
                x if x == opx::glGetActiveUniformARB => { let Some(fp) = self.glGetActiveUniformARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_programObj = w(k); k += 1; let p_index = w(k); k += 1; let p_maxLength = w(k) as i32; k += 1; let length_at = w(k); k += 1; let size_at = w(k); k += 1; let type_at = w(k); k += 1; let name_at = w(k); k += 1; let mut length_out = vec![0u8; ((1).max(0) as usize) * 4]; let mut size_out = vec![0u8; ((1).max(0) as usize) * 4]; let mut type_out = vec![0u8; ((1).max(0) as usize) * 4]; let mut name_out = vec![0u8; (((p_maxLength as i64)).max(0) as usize) * 1]; let _ = k; (fp)(p_programObj, p_index, p_maxLength, length_out.as_mut_ptr().cast::<c_void>().cast_const(), size_out.as_mut_ptr().cast::<c_void>().cast_const(), type_out.as_mut_ptr().cast::<c_void>().cast_const(), name_out.as_mut_ptr().cast::<c_void>().cast_const()); if length_at != 0 { write(length_at, &length_out); } if size_at != 0 { write(size_at, &size_out); } if type_at != 0 { write(type_at, &type_out); } if name_at != 0 { write(name_at, &name_out); } Some(0) }
                x if x == opx::glGetUniformfvARB => { let Some(fp) = self.glGetUniformfvARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_programObj = w(k); k += 1; let p_location = w(k) as i32; k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((16).max(0) as usize) * 4]; let _ = k; (fp)(p_programObj, p_location, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetUniformivARB => { let Some(fp) = self.glGetUniformivARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_programObj = w(k); k += 1; let p_location = w(k) as i32; k += 1; let params_at = w(k); k += 1; let mut params_out = vec![0u8; ((16).max(0) as usize) * 4]; let _ = k; (fp)(p_programObj, p_location, params_out.as_mut_ptr().cast::<c_void>().cast_const()); if params_at != 0 { write(params_at, &params_out); } Some(0) }
                x if x == opx::glGetShaderSourceARB => { let Some(fp) = self.glGetShaderSourceARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_obj = w(k); k += 1; let p_maxLength = w(k) as i32; k += 1; let length_at = w(k); k += 1; let source_at = w(k); k += 1; let mut length_out = vec![0u8; ((1).max(0) as usize) * 4]; let mut source_out = vec![0u8; (((p_maxLength as i64)).max(0) as usize) * 1]; let _ = k; (fp)(p_obj, p_maxLength, length_out.as_mut_ptr().cast::<c_void>().cast_const(), source_out.as_mut_ptr().cast::<c_void>().cast_const()); if length_at != 0 { write(length_at, &length_out); } if source_at != 0 { write(source_at, &source_out); } Some(0) }
                x if x == opx::glBindAttribLocationARB => { let Some(fp) = self.glBindAttribLocationARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_programObj = w(k); k += 1; let p_index = w(k); k += 1; let name_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_programObj, p_index, if name_v.is_empty() { std::ptr::null() } else { name_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glGetActiveAttribARB => { let Some(fp) = self.glGetActiveAttribARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_programObj = w(k); k += 1; let p_index = w(k); k += 1; let p_maxLength = w(k) as i32; k += 1; let length_at = w(k); k += 1; let size_at = w(k); k += 1; let type_at = w(k); k += 1; let name_at = w(k); k += 1; let mut length_out = vec![0u8; ((1).max(0) as usize) * 4]; let mut size_out = vec![0u8; ((1).max(0) as usize) * 4]; let mut type_out = vec![0u8; ((1).max(0) as usize) * 4]; let mut name_out = vec![0u8; (((p_maxLength as i64)).max(0) as usize) * 1]; let _ = k; (fp)(p_programObj, p_index, p_maxLength, length_out.as_mut_ptr().cast::<c_void>().cast_const(), size_out.as_mut_ptr().cast::<c_void>().cast_const(), type_out.as_mut_ptr().cast::<c_void>().cast_const(), name_out.as_mut_ptr().cast::<c_void>().cast_const()); if length_at != 0 { write(length_at, &length_out); } if size_at != 0 { write(size_at, &size_out); } if type_at != 0 { write(type_at, &type_out); } if name_at != 0 { write(name_at, &name_out); } Some(0) }
                x if x == opx::glGetAttribLocationARB => { let Some(fp) = self.glGetAttribLocationARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_programObj = w(k); k += 1; let name_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; let r = (fp)(p_programObj, if name_v.is_empty() { std::ptr::null() } else { name_v.as_ptr().cast::<c_void>() }); Some(r as u32) }
                x if x == opx::glCompressedTexImage3DARB => { let Some(fp) = self.glCompressedTexImage3DARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_level = w(k) as i32; k += 1; let p_internalformat = w(k); k += 1; let p_width = w(k) as i32; k += 1; let p_height = w(k) as i32; k += 1; let p_depth = w(k) as i32; k += 1; let p_border = w(k) as i32; k += 1; let p_imageSize = w(k) as i32; k += 1; let data_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_level, p_internalformat, p_width, p_height, p_depth, p_border, p_imageSize, if data_v.is_empty() { std::ptr::null() } else { data_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glCompressedTexSubImage3DARB => { let Some(fp) = self.glCompressedTexSubImage3DARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_level = w(k) as i32; k += 1; let p_xoffset = w(k) as i32; k += 1; let p_yoffset = w(k) as i32; k += 1; let p_zoffset = w(k) as i32; k += 1; let p_width = w(k) as i32; k += 1; let p_height = w(k) as i32; k += 1; let p_depth = w(k) as i32; k += 1; let p_format = w(k); k += 1; let p_imageSize = w(k) as i32; k += 1; let data_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_level, p_xoffset, p_yoffset, p_zoffset, p_width, p_height, p_depth, p_format, p_imageSize, if data_v.is_empty() { std::ptr::null() } else { data_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glCompressedTexImage1DARB => { let Some(fp) = self.glCompressedTexImage1DARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_level = w(k) as i32; k += 1; let p_internalformat = w(k); k += 1; let p_width = w(k) as i32; k += 1; let p_border = w(k) as i32; k += 1; let p_imageSize = w(k) as i32; k += 1; let data_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_level, p_internalformat, p_width, p_border, p_imageSize, if data_v.is_empty() { std::ptr::null() } else { data_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glCompressedTexSubImage1DARB => { let Some(fp) = self.glCompressedTexSubImage1DARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_level = w(k) as i32; k += 1; let p_xoffset = w(k) as i32; k += 1; let p_width = w(k) as i32; k += 1; let p_format = w(k); k += 1; let p_imageSize = w(k) as i32; k += 1; let data_v: Vec<u8> = if w(k) == u32::MAX { let (at, n) = (w(k + 1), w(k + 2) as usize); k += 3; let mut v = vec![0u8; n]; if at != 0 { read(at, &mut v); } v } else { let n = w(k) as usize; let v: Vec<u8> = a.iter().skip(k + 1).flat_map(|x| x.to_le_bytes()).take(n).collect(); k += 1 + n.div_ceil(4); v }; let _ = k; (fp)(p_target, p_level, p_xoffset, p_width, p_format, p_imageSize, if data_v.is_empty() { std::ptr::null() } else { data_v.as_ptr().cast::<c_void>() }); Some(0) }
                x if x == opx::glGetCompressedTexImageARB => { let Some(fp) = self.glGetCompressedTexImageARB else { return Some(0) }; #[allow(unused_mut)] let mut k = 0usize; let p_target = w(k); k += 1; let p_level = w(k) as i32; k += 1; let img_at = w(k); k += 1; let mut img_out = vec![0u8; ((0).max(0) as usize) * 1]; let _ = k; (fp)(p_target, p_level, img_out.as_mut_ptr().cast::<c_void>().cast_const()); if img_at != 0 { write(img_at, &img_out); } Some(0) }
                _ => None,
            }
        }
    }
}
