def valid_triangle(sides):
    a = sides[0]
    b = sides[1]
    c = sides[2]
    if (a + b >= c) and (b + c >= a) and (a + c >= b):
        return True
    else: return False


def equilateral(sides):
    a = sides[0]
    b = sides[1]
    c = sides[2]
    if not valid_triangle(sides):
        return False

    if 0 in sides:
        return False

    return a == b and b == c


def isosceles(sides):
    a = sides[0]
    b = sides[1]
    c = sides[2]
    if not valid_triangle(sides):
        return False

    if 0 in sides:
        return False
    
    return a == b or a == c or b == c


def scalene(sides):
    a = sides[0]
    b = sides[1]
    c = sides[2]
    if not valid_triangle(sides):
        return False
    
    if 0 in sides:
        return False
    
    return a != b and a != c and b != c

