#ifndef _PORTS_H_
#define _PORTS_H_

#include <stdint.h>

#define PORTS_COUNT 0x1000

void ports_cbRegister(uint32_t start, uint32_t count, uint8_t(*readb)(void*, uint32_t), uint16_t(*readw)(void*, uint32_t), void (*writeb)(void*, uint32_t, uint8_t), void (*writew)(void*, uint32_t, uint16_t), void* udata);
void ports_init();

#endif
