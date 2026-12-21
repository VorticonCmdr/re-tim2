#ifndef TIM2_PROGRESS_H
#define TIM2_PROGRESS_H

/* BCC -Y allocates the public stubs in reverse declaration order. */
void new_progress(char *, char *);
void load_progress(char *);
void save_progress(char *);
char *next_puzzle(int);
int record_solution(void);
int puzzle_status(int);
int puzzle_number(int, int);
int current_bin(void);
int puzzle_index(void);
int unsolved_count(void);
void unlock_puzzles(void);
long system_id(void);
int check_system_id(int);
char *puzzle_name(int, int);
int bin_solved(int);
unsigned bin_size(int);
char far *read_player_name(char *);
char *unused_save_path(void);
char far *player_name(void);
void remember_player(void);
char far *last_player(void);
int puzzle_solved(int);
void use_guest(void);
int is_guest(void);
int valid_progress(int);
void progress_defaults(void);

#endif
