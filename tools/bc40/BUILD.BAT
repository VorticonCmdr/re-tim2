@echo off
bcc -c -mm -2 driver.c > driver.log
bcc -c -mm -2 -O -G -Z -ocprobe.obj match.c > cprobe.log
bcc -c -mm -2 -O -G -Z -k -P -ocppprobe.obj match.c > cppprobe.log
tlink /m c0m+driver+cprobe,cprobe,cprobe,cm > clink.log
tlink /m c0m+driver+cppprobe,cppprobe,cppprobe,cm > cpplink.log
exit
