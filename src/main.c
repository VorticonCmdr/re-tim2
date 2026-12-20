/* 1436:0006. Borland medium model: near data, far calls. */
extern unsigned _stklen;
extern char config_path[];
extern int use_ems, no_ems, memory_override;
extern unsigned char ems_available;

void find_config(char **argv);
void read_config(char *path);
void parse_args(int argc, char **argv);
unsigned long init_memory(unsigned long, unsigned long, int);
int _OvrInitEms(unsigned, unsigned, unsigned);
void init_game(void);
int sierra_intro(void);
int title_intro(void);
void credits(void);
void game_loop(void);
void shutdown(int);

void main(int argc, char **argv)
{
    unsigned long available;

    _stklen = 3072;
    find_config(argv);
    read_config(config_path);
    parse_args(argc, argv);
    no_ems = !use_ems;
    available = init_memory(0x8c000UL, 0x40000UL, memory_override);
    if (!no_ems && ems_available && available > 400000UL)
        _OvrInitEms(0, 0, 0);

    init_game();
    if (!sierra_intro() && !title_intro())
        credits();
    game_loop();
    shutdown(1);
}
