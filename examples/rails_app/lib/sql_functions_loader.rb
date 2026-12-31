# Loads db/functions/*.sql into the database. Required from rails_helper, so
# it (and every SQL file) is a global spec dependency, as in a production app.
module SqlFunctionsLoader
  def self.load_all
    Dir[Rails.root.join("db/functions/*.sql")].sort.each do |path|
      ActiveRecord::Base.connection.execute(File.read(path))
    end
  end
end
