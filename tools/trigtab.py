"""Generate C data for the two tables at 211B:000A and 211B:100C."""
from math import atan, cos, floor, pi


def cosine(i):
    # The half-turn includes both endpoints. Keep the exact zero at pi/2
    # independent of which side of zero the host cosine approximation lands on.
    if i == 1024:
        return 0
    return floor(16384 * cos(i * pi / 2048))


def arctangent(i):
    # Equal magnitudes are handled separately, so the ratio is always < 1.
    return floor(atan(i / 512) * 2048 / pi)


def array(name, function, count):
    values = [str(function(i)) for i in range(count)]
    lines = [', '.join(values[i:i+12]) for i in range(0, count, 12)]
    return f'int {name}[{count}] = {{\n    ' + ',\n    '.join(lines) + '\n};\n'


def source():
    return array('cos_table', cosine, 2049) + array('atan_table', arctangent, 512)
