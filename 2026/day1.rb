puts "********** DAY 1 ADVENT OF CODE **********"

itemsCount = Hash.new(0)
f = File.open("day1.txt", "r")
f.each_line do |line|
  itemsCount[line.to_i] += 1
end

itemsCount = itemsCount.sort_by {|_key, value| value}

part1 = itemsCount.reverse.to_h.keys.first(3).reduce(:*)
part2 = itemsCount.to_h.keys.first(3).reduce(:*)

puts "Result part 1: #{part1}"
puts "Result part 2: #{part2}"

f.close
