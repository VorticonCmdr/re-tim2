"""Medium-model CM.LIB contributions to TIM2's resident runtime."""
from .runtime import extract_members, segments

# THEADR names in link order. Use short, unique object names to avoid
# collisions with game modules such as STRINGS, SIGNAL and SCREEN.
RUNTIME = """
_abort.c _stpcpy.c abort.c atexit.c chdir.cas del.cpp delarray.cpp delf.cpp delfarry.cpp
doscmd.c dosenv.c dosfattr.cas dosgdriv.c errormsg.c exit.c files.c files2.c fmode.c
f_lxmul.asm f_pcmp.asm f_scopy.asm getdate.c getdisk.c getvect.cas heaplen.c h_ldiv.asm
h_llsh.asm h_lrsh.asm h_lursh.asm h_pada.asm h_padd.asm h_pina.asm ioerror.cas
isatty.cas longtoa.cas lseek.cas mkdir.cas mkname.c new.cpp n_lxmul.asm n_pcmp.asm
reada.cas remove.cas setbuf.c setdate.cas setupio.c sigdata.c stime.c ctype.c tolower.c
toupper.c unlink.cas vprinter.cas vram.cas wscroll.c xxa.cpp xxv.cpp brk.cas calloc.c
cputype.asm farheap.asm fbrk.c ioctl.cas nearheap.asm signal.c _access.c _timecvt.c
_srchpth.c access.c atol.cas chmoda.cas close.c closea.cas eof.cas fclose.c fflush.c
fgets.c findfirs.cas flushall.c fopen.c fprintf.c fputs.c fread.c fseek.c fullpath.c
fwrite.c getc.cas getdcwd.cas getenv.cas memcpy.cas memset.cas movmem.cas open.cas
opena.cas perror.c printf.c putc.c read.cas readu.asm rename.cas srchenv.c srchstr.c
setvbuf.c sprintf.c strcat.cas strchr.cas strcpy.cas stricmp.cas strlen.cas strncpy.cas
timecvt.c tzset.cas write.c writea.cas xalloc.cpp xfclose.c xfflush.c xmsg.cpp xx.cpp
cprintf.c crtinit.cas cvtfak.asm exec.asm execl.c getch.cas gptext.c kbhit.cas
loadprog.c movetext.c putch.c realcvt.asm screen.c scroll.c setargv.asm setblock.cas
setenvp.asm wherexy.c
""".split()
CM_RUNTIME = {name: f'CM{i}' for i, name in enumerate(RUNTIME)}
CM_RUNTIME['cvtfak.asm'] = 'CVTFAK'

# These objects contribute to both _TEXT and _TEXTC.
CM_STRINGS = {'ctor2.cpp': 'CTOR2', 'ctor3.cpp': 'CTOR3', 'strings.cpp': 'CSTRINGS'}

# The second occurrences of these THEADRs export the far-pointer variants.
CM_FAR = {'memcmp.cas': 'FMEMCMP', 'memcpy.cas': 'FMEMCPY',
          'memset.cas': 'FMEMSET', 'strcmp.cas': 'FSTRCMP'}
CM_OBJECTS = [*CM_RUNTIME.values(), *CM_STRINGS.values(), *CM_FAR.values()]


def extract_runtime(work):
    lib = work / 'CM.LIB'
    extract_members(lib, {**CM_RUNTIME, **CM_STRINGS})
    extract_members(lib, CM_FAR, occurrence=2)

    # _CVTSEG uses the first entry in CVTFAK. All three scan vectors
    # refer to the second entry, five bytes later in the same _TEXT.
    blocks = list(segments(work / 'CVTFAK.OBJ'))
    if blocks[0][:2] != ('_TEXT', 'CODE'):
        raise ValueError('Expected CVTFAK _TEXT as segment 1')
    for segment, initial in [('_CVTSEG', bytes(2)), ('_SCNSEG', b'\x05\0' * 3)]:
        (data, refs), = [(d, r) for n, cls, d, _, r in blocks if (n, cls) == (segment, 'DATA')]
        if data != initial or refs != [(off, 1, 0x54, 1) for off in range(0, len(initial), 2)]:
            raise ValueError(f'Unexpected CVTFAK {segment} initializer or offset fixups')
