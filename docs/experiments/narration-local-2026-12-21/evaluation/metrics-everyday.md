| Model | Variant, PR | Start: level / swap MB / claude procs | `num_ctx` | Prompt tokens | Output tokens | Wall cold / warm s | Load s | tok/s | RSS peak MB | `ollama ps` size | Peak level / swap MB | Peak load | End | Gate checks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4b | B 505 | 1 / 7155.56 / 5 | 4096 | 1199 (est 2468) | 1351 | 23.37 / 24.51 | 0.5 | 64.45 | 3305 | ['3.3', 'GB'] | 1 / 7156 | 4.67 | stop  | dropped=8 missing_units=3 |
| 4b | B 539 | 1 / 7163.56 / 5 | 4096 | 399 (est 1096) | 243 | 6.2 / 4.31 | 2.0 | 68.78 | 3219 | ['3.3', 'GB'] | 1 / 7164 | 5.55 | stop  | dropped=1 missing_units=0 |
| 4b | B 549 | 1 / 7163.56 / 5 | 4096 | 688 (est 1581) | 614 | 10.87 / 11.12 | 0.5 | 67.46 | 3304 | ['3.3', 'GB'] | 1 / 7164 | 5.14 | stop  | dropped=1 missing_units=0 |
| 4b | C 505 | 1 / 7155.56 / 5 | 9216 | 4001 (est 6920) | 1800 | 43.04 / aborted 7.97 | 0.8 | 51.21 | 4048 | ['4.1', 'GB'] | 1 / 7156 | 15.27 | length  |  |
| 4b | C 539 | 1 / 7155.56 / 5 | 6144 | 1979 (est 3881) | 481 | 11.25 / 10.86 | 0.5 | 63.59 | 3609 | ['3.7', 'GB'] | 1 / 7156 | 3.84 | stop  | dropped=1 missing_units=0 |
| 4b | C 549 | 1 / 7155.56 / 5 | 7168 | 2624 (est 4833) | 837 | 18.64 / 16.78 | 0.5 | 60.91 | 3753 | ['3.8', 'GB'] | 1 / 7156 | 3.28 | stop  | dropped=3 missing_units=1 |
