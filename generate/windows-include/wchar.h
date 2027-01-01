/* On Windows, VmbCommonTypes.h includes <wchar.h> for nothing but wchar_t.
   <stddef.h>, which comes with clang, defines that. This file stands in for the
   one of the Windows SDK, so that the bindings can be generated without it. */
#include <stddef.h>
