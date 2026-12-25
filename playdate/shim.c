#include "pd_api.h"
#include <string.h>

static PlaydateAPI *pd;
extern int update(void *);

void present(const uint8_t *pixels) {
    memcpy(pd->graphics->getFrame(), pixels, LCD_ROWS * LCD_ROWSIZE);
    pd->graphics->markUpdatedRows(0, LCD_ROWS - 1);
}

int eventHandler(PlaydateAPI *api, PDSystemEvent event, uint32_t arg) {
    if (event == kEventInit) {
        pd = api;
        pd->system->setUpdateCallback(update, NULL);
    }
    return 0;
}
