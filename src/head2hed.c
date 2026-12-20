/* 226E:0970. Head-to-head match setup and results. */
#include "turns.h"

extern int match_length, time_a, time_b, two_player, round_index;
extern char name_a[11], name_b[11], draft_a[11], draft_b[11];
extern int dialog_result;
extern char result_message[];

int draft_rounds = 5, draft_time_a = 2700, draft_time_b = 2700;

char far *get_string(unsigned);
char far *far_copy(char far *, const char far *);
int sprintf(char *, const char *, ...);
void select_default_cursor(void);
void set_edit_text(int, char far *, int);
int bind_widget(int, int (*)(WidgetPtr, int), void far *);
void enable_widget(int, int);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, int, int);
void match_event(unsigned);
int setup_digit(WidgetPtr, int);
void refresh_setup(void);

int setup_match(void)
{
    int result;
    int order[] = {20012, 20011, 20016, 20015, 20014, 20013,
                   20006, 20007, 20010, 20009, 0};

    result = 1;
    match_length = 3;
    time_a = 2700;
    time_b = 2700;
    draft_rounds = match_length;
    draft_time_a = time_a;
    draft_time_b = time_b;
    two_player = 1;
    if (!draft_a[0])
        far_copy(draft_a, get_string(2100));
    if (!draft_b[0])
        far_copy(draft_b, get_string(2101));
    select_default_cursor();
    if (load_interface("HEDTOHED.ITF", 0)) {
        widget_order(20006, 20010, order);
        set_edit_text(20006, draft_a, 11);
        set_edit_text(20007, draft_b, 11);
        bind_widget(20002, setup_digit, 0);
        bind_widget(20003, setup_digit, 0);
        enable_widget(20002, 1);
        enable_widget(20003, 1);
        bind_widget(20004, setup_digit, 0);
        bind_widget(20005, setup_digit, 0);
        enable_widget(20004, 1);
        enable_widget(20005, 1);
        bind_widget(20001, setup_digit, 0);
        enable_widget(20001, 1);
        refresh_setup();
        draw_field(20000);
        run_dialog(&dialog_result, match_event, level_number);
        close_dialog(20000, 1, 0, 0);
        unload_interface(0, level_number);
        if (dialog_result == 2)
            result = 2;
    } else
        result = 2;
    score_a = score_b = round_index = 0;
    return result;
}

/* 226E:0B24. The match length stays odd. Time changes in five-second
   increments, bounded to 10..90 seconds per player. */
void match_event(unsigned id)
{
    /* A single switch makes BCC 4.00 use BX for the comparisons.
       Keep the ID in AX until the jump table for 20006..20011.
       Each JA reuses the flags from the preceding equality test. */
    _AX = id;
    if (_AX == 20012) goto more_rounds;
    asm ja time_controls
    switch (_AX -= 20006) {
    default: goto done;

time_controls:
        if (_AX == 20015) goto less_a;
        asm ja high_controls
        if (_AX == 20013) goto less_b;
        asm cmp ax, 20014
        asm jne unchanged
        asm jmp more_b
unchanged:
        goto done;
high_controls:
        if (_AX == 20016) goto more_a;
        asm cmp ax, 0fe64h
        asm je cancel
        goto done;

    case 3: /* 20009, accept */
        far_copy(name_a, draft_a);
        far_copy(name_b, draft_b);
        match_length = draft_rounds;
        time_a = draft_time_a;
        time_b = draft_time_b;
        dialog_result = 1;
        goto done;
    case 4: /* 20010, cancel */
cancel:
        dialog_result = 2;
        mode = 7;
        goto done;
    case 0: /* 20006, name A */
        if (!draft_a[0])
            far_copy(draft_a, name_a);
        goto done;
    case 1: /* 20007, name B */
        /* Both empty-name paths in the original restore player A. */
        if (!draft_b[0])
            far_copy(draft_a, name_a);
        goto done;
more_rounds:
        draft_rounds += 2;
        draft_rounds = draft_rounds < 9 ? draft_rounds : 9;
        goto done;
    case 5: /* 20011, fewer rounds */
        draft_rounds -= 2;
        draft_rounds = draft_rounds > 1 ? draft_rounds : 1;
        goto done;
less_a:
        draft_time_a -= 300;
        draft_time_a = draft_time_a > 600 ? draft_time_a : 600;
        goto done;
more_a:
        draft_time_a += 300;
        draft_time_a = draft_time_a < 5400 ? draft_time_a : 5400;
        goto done;
less_b:
        draft_time_b -= 300;
        draft_time_b = draft_time_b > 600 ? draft_time_b : 600;
        goto done;
more_b:
        draft_time_b += 300;
        draft_time_b = draft_time_b < 5400 ? draft_time_b : 5400;
    }
done:
    event_101c(20006, 0, 2);
    event_101c(20007, 0, 2);
}

int setup_digit(WidgetPtr w, int event)
{
    Digit far *data;
    int value;

    (void)event;
    /* Preserve the AX subtraction before indexing the table with BX. */
    _AX = w->id;
    switch (_AX -= 20001) {
    case 0: value = draft_rounds; break;
    case 1: value = draft_time_a / 600; break;
    case 2: value = draft_time_a / 60 % 10; break;
    case 3: value = draft_time_b / 600; break;
    case 4: value = draft_time_b / 60 % 10; break;
    }
    data = (Digit far *)(w + 1);
    if (data->frame != value) {
        data->frame = value;
        w->dirty = 2;
    }
    return 0;
}

void refresh_setup(void)
{
    WidgetPtr w;

    w = find_widget(20001);
    setup_digit(w, 0);
    w = find_widget(20002);
    setup_digit(w, 0);
    w = find_widget(20003);
    setup_digit(w, 0);
    w = find_widget(20004);
    setup_digit(w, 0);
    w = find_widget(20005);
    setup_digit(w, 0);
}

int show_match_result(int winner)
{
    char far *first, far *second, far *text;

    if (score_a != score_b) {
        first = winner ? name_b : name_a;
        second = winner ? name_a : name_b;
        text = get_string(2154);
        sprintf(result_message, "~S3%Fs, %Fs %Fs", first, second, text);
    } else {
        text = get_string(2155);
        sprintf(result_message, "~S3%Fs", text);
    }
    return !show_dialog(0, 31154, 31119, 31118, 0);
}
