// This library's module name is short on purpose: it has no web address,
// like `module myapp` in Go. mdr can't download it by this name, so a docs
// project must say where it lives:
//
//     require mdr-components-2 v0.1.0
//     replace mdr-components-2 => github.com/survek/mdr-components-2 v0.1.0
//
// A single .mdr file can't use it (it has no mdr.mod for the replace). See
// README.md.
module mdr-components-2

mdr 0.1
