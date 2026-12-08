def square(number):
    if number >= 1 and number <= 64:
        return 2**(number - 1)

    else:    
        raise ValueError("square must be between 1 and 64")
   
def total():
    result = 0
    for square in range(1, 65):
        result += 2**(square - 1)

    return result
