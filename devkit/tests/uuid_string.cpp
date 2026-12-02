#include <maya/MUuid.h>

int main() {
    const MUuid uuid(MString("00112233-4455-6677-8899-AABBCCDDEEFF"));
    const MString text = uuid;
    return uuid.valid() && text == "00112233-4455-6677-8899-aabbccddeeff" && MUuid(text) == uuid ? 0 : 1;
}
