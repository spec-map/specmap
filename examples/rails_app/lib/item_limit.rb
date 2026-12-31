module ItemLimit
  MAXIMUM = 100

  def self.check!(rows)
    raise LimitReachedError, "rows" if rows > MAXIMUM

    rows
  end
end
