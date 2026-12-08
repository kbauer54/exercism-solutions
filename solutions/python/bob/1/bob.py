def is_question(text):
    return text.strip().endswith("?")

def is_yell(text):
    return text.isupper()

def is_silence(text):
    return not text.strip()

def response(hey_bob):
    if is_silence(hey_bob):
        return "Fine. Be that way!"
    elif is_yell(hey_bob) and is_question(hey_bob):
        return "Calm down, I know what I'm doing!"
    elif is_yell(hey_bob):
        return "Whoa, chill out!"
    elif is_question(hey_bob):
        return "Sure."
    else:
        return "Whatever."
    
