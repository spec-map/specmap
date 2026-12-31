class WelcomeMailer < ApplicationMailer
  def welcome(enrollment)
    @enrollment = enrollment
    mail(
      to: enrollment.user.email,
      subject: I18n.t("welcome_mailer.welcome.subject", library: enrollment.library.name)
    )
  end
end
