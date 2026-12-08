puts "********** DAY 3 ADVENT OF CODE **********"

def build_btn(value)
  first_char = value[1]
  case first_char
    when "*"
      input = value[2].to_i
      return ->(val) { multiply(val, input) }
    when "/"
      input = value[2].to_i
      return ->(val) { divide(val, input) }
    when "o"
      return ->(val) { oct(val) }
    when "b"
      return ->(val) { bksp(val) }
    else
      if value.length > 3
        return ->(val) { replace(val, first_char.to_i, value[4].to_i) }
      else
        return ->(val) { append(val, first_char.to_i) }
      end
  end
end


def multiply(value1, value2)
  return value1*value2
end

def append(value, number)
  return (value*10)+number
end

def divide(value, number)
  if value == 0
    return 0
  end
  return value/number
end

def replace(value, number1, number2)
  return (value.to_s.gsub! number1.to_s, number2.to_s).to_i
end

def oct(value)
  base_8 = ""
  base_10 = value
  while base_10 > 0
    remainder = base_10 % 8
    base_10 = (base_10/8).to_i
    base_8 = "#{remainder}#{base_8}"
  end
  return base_8.to_i
end

def bksp(value)
  if value <= 9
    return 0
  end
  return (value/10).to_i
end

buttons = Hash.new
results = [0]
File.open("day5.txt", "r") do |file|
  file.each_line do |line|
    options = line.split(" ")
    for option in options
      buttons[option] = build_btn(option)
    end
  end
end

part1_sum = 0
#Part 1
for round in 0..2
  round_results = Array.new
  for value in results
    buttons.each do |key, btn|
      result = btn.call(value)
      if !round_results.include? result and !results.include? result
        round_results.push(result)
        part1_sum += result
      end
    end
  end
  results.concat round_results
end

puts "Result part 1: #{part1_sum}"

part2_sum = part1_sum
# Part 2
loop do
  round_results = Array.new
  for value in results
    buttons.each do |key, btn|
      result = btn.call(value)
      if !results.include? result and !round_results.include? result and result < 10000
        part2_sum += result
        round_results.push(result)
      end
    end
  end
  if round_results.size == 0
    break
  else
    results.concat round_results
  end
end

puts "Result part 2: #{part2_sum}"
