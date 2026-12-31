# Namespace module with a table prefix, as in a production app (app/models/lending.rb).
module Lending
  def self.table_name_prefix = "lending_"
end
