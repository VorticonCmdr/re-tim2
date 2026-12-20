/* 336B:0206. RESOURCE.CFG uses whitespace between the key and '='.
   Count recognized keys even when the value is unknown or ignored. */
#include "config.h"

int config_video = 8;
int audio_a = -2, audio_b = -2;
int use_ems = 0, mouse_driver = 0, joystick_driver = 0;
int config_reserved[2] = {0, 0};
int memory_override = 0, demo_mode = 0;

static char *keys[] = {
    "VideoDrv", "SoundDrv", "AudioDrv", "JoyDrv", "KeyDrv",
    "MouseDrv", "MemoryDrv", "Override", "Demo"
};
static char *sound_names[] = {
    "STD.DRV", "TANDY.DRV", "ADL.DRV", "MT32.DRV",
    "SBPRO.DRV", "IBMPS1.DRV", "PROAUDIO.DRV", "GENMIDI.DRV"
};
static char *audio_names[] = {
    "AUDBLAST.DRV", "AUDPS1.DRV", "AUDTANDY.DRV", "AUDPRO.DRV"
};

void *fopen(char *, char *);
char *fgets(char *, int, void *);
int fclose(void *);
int stricmp(const char *, const char *);

int read_config(char *path)
{
    void *file;
    char *key, *end;
    int count = 0;
    char line[80];
    register char *value;
    register int i;

    if (!path) path = "RESOURCE.CFG";
    file = fopen(path, "rt");
    if (!file) return count;
    while (fgets(line, sizeof(line), file)) {
        key = line;
        while (*key && *key <= ' ') key++;
        value = key;
        while (*value && *value > ' ') value++;
        /* The original advances even when the key ends at the NUL. */
        *value++ = 0;
        while (*value && *value++ != '=') ;
        while (*value && *value <= ' ') value++;
        end = value;
        while (*end && *end > ' ') end++;
        *end = 0;

        for (i = 0; i < 9 && stricmp(keys[i], key); i++) ;
        count++;
        switch (i) {
        case 0: /* VideoDrv */
            break;
        case 1: /* SoundDrv */
            for (i = 0; i < 8 && stricmp(sound_names[i], value); i++) ;
            switch (i) {
            case 0: audio_a = -2; audio_b = 0; break;
            case 1: audio_a =  2; audio_b = 1; break;
            case 2: audio_a = -2; audio_b = 2; break;
            case 3: audio_a = -2; audio_b = 3; break;
            case 4: audio_a =  0; audio_b = 2; break;
            case 5: audio_a =  1; audio_b = 5; break;
            case 6: audio_a =  3; audio_b = 6; break;
            case 7: audio_a = -2; audio_b = 7; break;
            }
            break;
        case 2: /* AudioDrv */
            for (i = 0; i < 4 && stricmp(audio_names[i], value); i++) ;
            if (i < 4) audio_a = i;
            break;
        case 3: /* JoyDrv */
            joystick_driver = !stricmp(value, "JOYSTICK.DRV");
            break;
        case 4: /* KeyDrv */
            break;
        case 5: /* MouseDrv */
            mouse_driver = !stricmp(value, "STDMOUSE.DRV") || !stricmp(value, "NONE");
            break;
        case 6: /* MemoryDrv */
            if (!use_ems)
                use_ems = !stricmp(value, "ARM.DRV") || !stricmp(value, "NONE");
            break;
        case 7: /* Override */
            memory_override = !stricmp(value, "YES");
            break;
        case 8: /* Demo */
            demo_mode = !stricmp(value, "YES");
            break;
        default:
            count--;
        }
    }
    fclose(file);
    return count;
}
