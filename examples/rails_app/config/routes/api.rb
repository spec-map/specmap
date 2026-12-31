namespace :api do
  resources :libraries, only: %i[index create]
  resources :shelves, only: %i[index show create] do
    resources :rows, only: %i[create], controller: "shelf_items"
    get :export, on: :member
  end
end
