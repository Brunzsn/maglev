# Levitas sources (`lv/`)

Pure-Levitas parts of the Maglev package live here. They are shipped as the
`maglev.component` submodule:

```levitas
from maglev.component import Button
```

Current layout: `lv/maglev/component/*.lv` (one file per component family or
component). See `SPEC.md` §10 for the catalog and `LEVITAS_CHANGES.md` §1 for
the packaging support Levitas needs before these files can be imported.

The files in this directory are **stubs**: they document the planned
signatures and intended composition on top of `maglev.ui`. They are not
executed by any test yet.
