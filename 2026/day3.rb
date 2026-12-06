puts "********** DAY 3 ADVENT OF CODE **********"

TREE_CHAR = "#"

square_count = 0
check_coords = Hash.new{ |hash, key| hash[key] = []}
File.open("day3.txt", "r") do |file|
  y = 1
  file.each_line do |line|
    line.chomp!
    x = 0
    x_list = Array.new

    split = line.split(TREE_CHAR)
    if !line.end_with?(TREE_CHAR)
      split.pop
    end

    for t in split
      x += t.length+1

      for x2 in x_list
        d = x - x2
        y2 = y + d

        check_coords[y2].push([x2, x])
      end

      x_list.push(x)
    end
    matchs = check_coords[y].select{|coord| x_list.include?(coord[0]) && x_list.include?(coord[1]) }
    square_count += matchs.size
    y+=1
  end
end

puts "Result part 1: #{square_count}"
