def is_armstrong_number(number):
    number_string = str(number)
    exponent = len(number_string)

    sum = 0
    for c in number_string:
        sum += (int(c) ** exponent)

    return sum == number


