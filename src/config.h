#ifndef TIM2_CONFIG_H
#define TIM2_CONFIG_H

extern int audio_a, audio_b, use_ems, memory_override;
extern int mouse_driver, joystick_driver, demo_mode;
int read_config(char *path);

#endif
