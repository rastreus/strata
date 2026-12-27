#include <stdbool.h>

// The disk under blood/play/store.blood, which has the whole protocol. `art` is
// read only. `journeys` is private to the app and has its three names in it.
bool storage_open(const char *art, const char *journeys);

// A journey may be there that cannot be read now. Nothing is written until it can.
bool storage_locked(void);

#ifdef DEBUG
// For the lanes. Renames refuse an occupied name, as on a Playdate, and the app
// dies at call `n` counted from the first call `op`. Letters as in recovery.h.
void storage_fault(bool refuse, char op, int n);
#endif
