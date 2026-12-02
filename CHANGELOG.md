# Changelog

All notable changes to this package are documented here. The package follows [semantic versioning](https://semver.org).

## 1.0.1

A security fix from an audit of the package, and the first version numbered as stable.

- Reading one property copied the thing a reference pointed at once for every entry of a list, and again at every further step of the path. A page of 20 KB with two lists of references could ask for gigabytes, and end the process that read it. A path is now walked without copying anything, and a step reads 1000 entries of a list at most.

## 0.1.0

- An agent skill in `skills/json-ld-reader`.
- The first version: `read` for a page's HTML, `parse` for JSON-LD itself, and `Thing` to read properties by their path, through graphs, lists, and references.
