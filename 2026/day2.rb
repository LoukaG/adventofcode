puts "********** DAY 2 ADVENT OF CODE **********"

PATTERN = "roygbv"
SIZE = PATTERN.length
pos = 1
distance = 0
max_distance = 0

File.open("day2.txt", "r") do |file|
  file.each_line do |line|
    line.slice! "\n"
    # Part 1
    for c in line.chars
      index = PATTERN[pos..SIZE].index(c)
      if index.nil?
        index = PATTERN.index(c)+1
        distance += (SIZE-pos) + index
        pos = index
      else
        pos += index + 1
        distance += index + 1
      end
    end

    # Part 2
    w_count = line.chars.tally
    max_distance = w_count.map{|k, v| [k, v*SIZE]}.to_h.values.reduce(:+) - SIZE + 1
  end
end

puts "Result part 1: #{distance}"
puts "Result part 2: #{max_distance}"
