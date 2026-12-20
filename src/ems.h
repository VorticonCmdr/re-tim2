#ifndef TIM2_EMS_H
#define TIM2_EMS_H

extern int no_ems, ems_pages;
extern unsigned char ems_available, ems_version;
extern void far *ems_page;
#define EMS_SEGMENT ((unsigned)((unsigned long)ems_page >> 16))

unsigned open_local_heap(int);
void close_local_heap(void);
void far *allocate_local(unsigned long, int, int);
void free_local(void far *);

int map_ems(int);
int create_ems(int);
void release_memory(int);
void far *allocate_ems(unsigned long, int, int);
void free_ems(void far *);
int map_ems_pages(int, int);
void far *map_ems_offset(int, unsigned long);
void far *map_ems_upper(int, unsigned long);
void prepare_ems(int);
void release_default_ems(void);
void restore_ems(void);

#endif
