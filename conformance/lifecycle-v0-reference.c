/* Independent host reference for synthetic lifecycle records only. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

enum { WIDTH = 104, LANES = 12 };

static uint64_t lane(const unsigned char *p) {
    uint64_t v = 0;
    for (unsigned i = 0; i < 8; ++i) v |= (uint64_t)p[i] << (8u*i);
    return v;
}

static int decode(const unsigned char *b, size_t length, uint64_t *fields) {
    if (length != WIDTH || b[0] != 0 || b[1] < 1 || b[1] > 7) return 0;
    for (size_t i = 2; i < 8; ++i) if (b[i] != 0) return 0;
    uint64_t f[LANES];
    for (size_t i = 0; i < LANES; ++i) f[i] = lane(b+8+8*i);
    if (!f[0] || !f[1] || !f[3] || !f[4] || !f[5] ||
        ((!f[6]) != (!f[7])) || (b[1] >= 6 && !f[8]) ||
        (!f[9] && !f[10]) || f[11] >= f[1]) return 0;
    memcpy(fields, f, sizeof f);
    return 1;
}

static int hex_digit(int c) {
    if (c >= '0' && c <= '9') return c-'0';
    if (c >= 'a' && c <= 'f') return c-'a'+10;
    return -1;
}

int main(void) {
    unsigned char golden[WIDTH];
    for (size_t i=0; i<WIDTH; ++i) {
        int hi=hex_digit(getchar()), lo=hex_digit(getchar());
        if (hi<0 || lo<0) return 2;
        golden[i]=(unsigned char)(16*hi+lo);
    }
    if (getchar()!='\n' || getchar()!=EOF) return 2;
    const uint64_t expected[LANES]={1,2,UINT64_C(0x0102030405060708),3,4,5,6,7,8,
        UINT64_C(0x0123456789abcdef),UINT64_C(0xfedcba9876543210),1};
    uint64_t out[LANES];
    assert(decode(golden,WIDTH,out));
    assert(memcmp(out,expected,sizeof out)==0);
    unsigned cases=0, rejected=0;
    for (size_t index=0;index<8;++index) for(unsigned v=0;v<256;++v) {
        unsigned char b[WIDTH]; memcpy(b,golden,WIDTH); b[index]=(unsigned char)v;
        int valid=index==1?(v>=1&&v<=7):v==0;
        memset(out,0xa5,sizeof out);
        uint64_t before[LANES]; memcpy(before,out,sizeof out);
        assert(decode(b,WIDTH,out)==valid);
        if (!valid) { assert(memcmp(before,out,sizeof out)==0); ++rejected; }
        ++cases;
    }
    for (size_t n=0;n<WIDTH;++n) { assert(!decode(golden,n,out)); ++rejected; ++cases; }
    assert(!decode(golden,WIDTH+1,out)); ++rejected; ++cases;
    const size_t nonzero[]={0,1,3,4,5,6,7,8};
    for (size_t i=0;i<sizeof nonzero/sizeof nonzero[0];++i) {
        unsigned char b[WIDTH]; memcpy(b,golden,WIDTH); memset(b+8+8*nonzero[i],0,8);
        assert(!decode(b,WIDTH,out)); ++rejected; ++cases;
    }
    unsigned char b[WIDTH]; memcpy(b,golden,WIDTH); memset(b+80,0,16);
    assert(!decode(b,WIDTH,out)); ++rejected; ++cases;
    memcpy(b,golden,WIDTH); b[96]=2;
    assert(!decode(b,WIDTH,out)); ++rejected; ++cases;
    printf("PASS host C golden record: %u mutation/length cases; %u rejected\n",cases,rejected);
    return 0;
}
