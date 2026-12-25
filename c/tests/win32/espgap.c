/* cible : win32 (Open Watcom, wcl386 -bt=nt -l=nt), programme de tests/hx_espgap.rs
   Ordonnanceur de fils de DKRNL32 (fork de HX de Bare86) : il n'écrit pas juste sous ESP. Le ftol de l'intro hjb2001 fait
   « add esp,0F4h » (+244) au lieu de « add esp,-12 » : pendant quelques instructions, des données vivantes sont SOUS ESP.
   Sous Windows rien n'écrit sur la pile d'un programme de façon asynchrone ; la préemption de HX y empilait son contexte.
   Ici : 256 octets témoins, ESP remonté au-dessus, attente, vérification, pendant qu'un second fil tourne. Résultat
   (passes, passes abîmées) dans ESPGAP.TXT. */
#include <windows.h>
#include <stdio.h>

/* 1 si les témoins ont été écrasés pendant l'attente */
unsigned gap(unsigned spins);
#pragma aux gap =                   \
    "sub esp,256"                   \
    "mov edi,esp"                   \
    "mov ecx,64"                    \
    "mov eax,0A5A5A5A5h"            \
    "cld"                           \
    "rep stosd"                     \
    "add esp,256"                   \
    "lp: dec edx"                 \
    "jnz lp"                      \
    "sub esp,256"                   \
    "mov edi,esp"                   \
    "mov ecx,64"                    \
    "mov eax,0A5A5A5A5h"            \
    "repe scasd"                    \
    "setnz al"                      \
    "movzx eax,al"                  \
    "add esp,256"                   \
    parm [edx] value [eax] modify [ecx edx edi];

static volatile LONG stop;

static DWORD WINAPI other(LPVOID arg)
{
    volatile unsigned n = 0;
    while (!stop) n++;
    return 0;
}

int main(void)
{
    FILE *f;
    DWORD id, t0;
    unsigned passes = 0, bad = 0;
    HANDLE h = CreateThread(NULL, 0, other, NULL, 0, &id);
    t0 = GetTickCount();
    while (GetTickCount() - t0 < 5000) {
        bad += gap(2000000);
        passes++;
    }
    stop = 1;
    WaitForSingleObject(h, 2000);
    f = fopen("ESPGAP.TXT", "w");
    fprintf(f, "%u %u %s\n", bad, passes, passes > 10 ? "enough" : "too few");
    fclose(f);
    return 0;
}
