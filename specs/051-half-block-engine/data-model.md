# Data model: Pixels

- **Pixels**: `cols`, `rows` (cell size), `samples` (`Vec<[u8; 3]>`, 2·cols × 4·rows, row-major).
  Displayed pixel (px, py), 0 ≤ px < cols, 0 ≤ py < 2·rows, averages samples (2px..2px+1,
  2py..2py+1).
