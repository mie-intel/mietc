# tcframe-python

Write tcframe test case generators in Python instead of C++, with the same
API. Documentation: https://mietc.mieintel.dev/generator/python/

```bash
pip install tcframe   # Python >= 3.10
python spec.py        # writes tc/ and runs ./solution on each input
```

Working examples are in [`examples/`](examples/). Tests:

```bash
cd python && python -m pytest tests
```
