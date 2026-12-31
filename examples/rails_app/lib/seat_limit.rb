module SeatLimit
  MAXIMUM = 5

  def self.check!(seats)
    raise LimitReachedError, "seats" if seats > MAXIMUM

    seats
  end
end
