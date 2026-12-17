use avatar_pipeline::{order_avatar_decision, AvatarResult, InfraiClient};

fn main() -> Result<(), String> {
    let client =
        InfraiClient::from_environment().map_err(|error| format!("client: {:?}", error))?;
    let image = client
        .upload_avatar("avatar.png", b"demo-avatar")
        .and_then(|image| client.crop_avatar(&image))
        .and_then(|image| client.optimize_avatar(&image))
        .map_err(|error| format!("image pipeline: {:?}", error))?;
    client
        .update_user_avatar("customer-42", &image)
        .map_err(|error| format!("user update: {:?}", error))?;
    let result = AvatarResult {
        user_id: "customer-42".into(),
        image_id: image.clone(),
        order_status: order_avatar_decision(&image).into(),
    };
    println!("{}: {}", result.user_id, result.order_status);
    Ok(())
}
