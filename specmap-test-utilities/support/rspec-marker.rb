marker = ENV["SPECMAP_RSPEC_MARKER"]
at_exit { File.write(marker, ARGV.join("\0")) if marker && File.basename($PROGRAM_NAME).include?("rspec") }
