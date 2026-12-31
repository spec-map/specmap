FactoryBot.define do
  factory :owner_enrollment, parent: :enrollment do
    role { :owner }
  end
end
