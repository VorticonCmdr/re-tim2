#ifndef TIM2_TOOLS_H
#define TIM2_TOOLS_H

/* BCC -Y allocates the public stubs in reverse declaration order. */
void remove_current_part(void);
void finish_turn_edit(void);
void drag_selection(void);
void drag_belt(void);
void drag_rope(void);
void drag_part(void);
void drag_keys(void);
void start_drag(void);
void flip_horizontal(void);
void flip_vertical(void);
void rotate_part(void);
void resize_selection(void);
int resize_left(void);
int resize_right(void);
int resize_top(void);
int resize_bottom(void);
int can_edit_part(void);
void remember_turn_edit(void);
int duplicate_part(void);
void reset_tools(void);
void handle_tools(void);
void preview_outside(void);

#endif
