require "pg"

TEMPLATE = "example_test"
PREFIX = "example_e2e_"

def connection
  PG.connect(
    host: ENV.fetch("DB_HOST", "127.0.0.1"),
    port: ENV.fetch("DB_PORT", 5433),
    user: ENV.fetch("DB_USER", "postgres"),
    password: ENV.fetch("DB_PASSWORD", "password"),
    dbname: "postgres"
  )
end

def quoted(name)
  raise ArgumentError, "refusing to touch #{name}" unless name.start_with?(PREFIX)
  PG::Connection.quote_ident(name)
end

def clone(conn, name, attempts = 50)
  conn.exec("CREATE DATABASE #{quoted(name)} TEMPLATE #{TEMPLATE}")
rescue PG::ObjectInUse
  raise if (attempts -= 1).zero?
  sleep 0.05
  retry
end

def drop(conn, name)
  conn.exec("DROP DATABASE IF EXISTS #{quoted(name)} WITH (FORCE)")
end

def owner_alive?(name)
  pid = name[/\A#{PREFIX}(\d+)_/o, 1]
  return false unless pid
  Process.kill(0, Integer(pid))
  true
rescue Errno::ESRCH
  false
rescue Errno::EPERM
  true
end

def stale(conn)
  conn.exec_params("SELECT datname FROM pg_database WHERE datname LIKE $1", ["#{PREFIX}%"])
    .map { |row| row["datname"] }
    .reject { |name| owner_alive?(name) }
end

action, *names = ARGV
conn = connection
case action
when "clone" then names.each { |name| clone(conn, name) }
when "drop" then names.each { |name| drop(conn, name) }
when "drop-stale" then stale(conn).each { |name| drop(conn, name) }
else abort "usage: databases.rb clone|drop|drop-stale [names...]"
end
