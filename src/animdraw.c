/* 35E3:049D. The command stream is word addressed. Each frame has
   its own start pointer and ends at opcode zero or a bitmap error 7. */
void video_line(int, int, int, int);

void draw_commands(AnimFrame far *frame, int x, int y, int flip)
{
    Bitmap far *bmp;
    int far *cmd = frame->commands;
    int op, x2, y2;
    register int dx, dy;
    bitmap_error = 0;
    while ((op = *cmd) != END_FRAME) {
        switch (op) {
        case ANIM_BITMAP:
            bmp = get_bitmap(cmd[1], cmd[2]);
            if (bmp) {
                if (flip & FLIP_X) dx = frame->w - cmd[3] - bmp->width;
                else dx = cmd[3];
                if (flip & FLIP_Y) dy = frame->h - cmd[4] - bmp->height;
                else dy = cmd[4];
                blit_bitmap(bmp, x + dx, y + dy, cmd[5] ^ flip);
            }
            break;
        case ANIM_BOX:
            pen_color = cmd[5];
            fill_color = cmd[6] & 255;
            fill_style = (cmd[6] & 0x8000) != 0;
            if (flip & FLIP_X) dx = frame->w - cmd[1] - cmd[3];
            else dx = cmd[1];
            /* The vertical flip also uses the width in the original. */
            if (flip & FLIP_Y) dy = frame->h - cmd[2] - cmd[3];
            else dy = cmd[2];
            fill_box(x + dx, y + dy, cmd[3], cmd[4]);
            break;
        case ANIM_LINE:
            pen_color = cmd[5];
            dx = cmd[1];
            dy = cmd[2];
            x2 = cmd[3];
            y2 = cmd[4];
            if (flip & FLIP_X) {
                dx = frame->w - dx;
                x2 = frame->w - x2;
            }
            if (flip & FLIP_Y) {
                dy = frame->h - dy;
                y2 = frame->h - y2;
            }
            video_line(x + dx, y + dy, x + x2, y + y2);
            break;
        case ANIM_PLAY:
            play_sound(cmd[1], 1, 1, 1);
            break;
        case ANIM_STOP:
            halt_sound(cmd[1]);
            break;
        default:
            /* An explicit no-op preserves the jump after ANIM_STOP. */
            (void)0;
        }
        cmd += command_words[op];
        if (bitmap_error == 7) break;
    }
}
