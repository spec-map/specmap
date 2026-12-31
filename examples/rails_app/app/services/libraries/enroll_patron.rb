module Libraries
  class EnrollPatron
    def initialize(library:, user:, role: :viewer)
      @library = library
      @user = user
      @role = role
    end

    def call
      raise ArgumentError, "no seats left" if @library.enrollments.count >= @library.seat_limit

      enrollment = @library.enrollments.create!(user: @user, role: @role)
      WelcomeMailer.welcome(enrollment).deliver_later
      enrollment
    end
  end
end
