/* C0M contributes 0xA2 bytes to DGROUP. Place the test table at DS:3100
   so TLINK resolves the only address reference as in this TIM2 build. */
unsigned char padding[0x3100 - 0xa2] = { 1 };
unsigned entries[64] = { 1 };
int main(void) {
    return 0;
}
