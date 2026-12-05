# tcframe (C++)

The C++ generator library mietc uses: the tcframe spec API, test data
generation and grading, with a Windows layer added. The `mietc` binary embeds
these headers, so you don't install this folder separately.

How to write a generator: https://mietc.mieintel.dev/generator/

## Build and test

```bash
cmake -S cpp -B cpp/build && cmake --build cpp/build -j4
cd cpp/build && ./test_unit && ./test_integration && ./test_ete
```
