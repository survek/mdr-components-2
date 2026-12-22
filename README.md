# mdr-components-2

A `Badge` component for [mdr](https://mdr.dev), and an example of a library
with a **short module name**: `module mdr-components-2` instead of
`module github.com/survek/mdr-components-2`.

## What a short name means

The module name is also where mdr downloads a library from. A name whose first
part has no dot isn't a web address (as in Go, where `module myapp` can't be
fetched with `go get`), so mdr never tries to fetch it by that name.

| Where | Works? |
|---|---|
| A docs project with a `replace` (below) | Yes |
| A single `.mdr` file with no `mdr.mod` | No: there is nowhere to write the `replace` |
| `mdr mod pin` in that project | No: the fingerprint must work without the `replace` |
| Another library that depends on this one | Only if every project using it adds the `replace` too |

Use a short name for libraries you only use in your own projects. For a public
library, use the real address, like
[mdr-components](https://github.com/survek/mdr-components).

## Use it in a docs project

```
// mdr.mod
require mdr-components-2 v0.1.0
replace mdr-components-2 => github.com/survek/mdr-components-2 v0.1.0
```

````mdr
```mdr
import two "mdr-components-2"
```

Status: <two.Badge label="stable" kind="ok" />
````

`kind` is `info` (default), `ok`, `warn` or `bad`.

## Work on it

```sh
mdr view example/index.mdr   # uses this folder (see example/mdr.mod)
mdr test
```

## Release

```sh
git tag v0.1.0 && git push origin v0.1.0
```

Never move or delete a pushed tag.
