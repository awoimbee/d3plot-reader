# d3plot-rs

An experimental Rust library for reading LS-DYNA d3plot files, with Python bindings.
I recommend using [lasso-python](https://github.com/open-lasso-python/lasso-python) instead.

## Related Projects

- [LS-DYNA](https://www.lstc.com/products/ls-dyna) - The finite element analysis software that generates d3plot files
- [lasso-python](https://github.com/open-lasso-python/lasso-python) - Python library for reading d3plot files (reference implementation)
- [dynareadout](https://github.com/anlijun/dynareadout_python) - Another Python library for reading d3plot files

## References

- [LS-DYNA manuals](https://www.lstc.com/download/manuals)


## femunzip

The femunzip binary is publically available from SIDACT: <https://www.sidact.de/user-area-1>.

I pulled the femunzip C library from the Lasso project: <https://github.com/open-lasso-python/lasso-python/tree/a9607eff8d397913a8834358e6450a5febcec8d8/src/lasso/femzip/lib>
Lasso being BSD-3, I assume it's fine to redistribute under MIT.
To get access to the library seems like one needs to ask SIDACT.
