//! Hosek-Wilkie RGB sky radiance.
//!
//! This is the atmospheric sky component of a procedural environment. The
//! model state is built once when the sky parameters change, then `radiance`
//! can be evaluated for every environment direction sampled by Harold.
//!
//! Directions use Harold's Y-up convention. `sun_direction` points from the
//! scene towards the sun. The sun itself is not part of the sky's radiance: it
//! is a distant light of its own (`sun_irradiance`), which the scene adds
//! beside the dome, so that it is sampled as the small bright disk it is.
//!
//! As measured against the reference's renderer (its physical_sky,
//! at several elevations, turbidities and directions): it shows
//! the model's linear Rec.709 radiance converted into the rendering space and
//! divided by UNITS, the same for every channel within half a percent. Below
//! the horizon it shows the model at the horizon (zenith angle 90 degrees) with
//! the true angle to the sun, so the lower half is the horizon's colour, lighter
//! looking away from the sun; the ground albedo enters only through the model.

use glam::{Mat3, Vec3};

/// The model's radiance over the reference renderer's sky radiance, measured.
pub const UNITS: f32 = 107.6;
use hw_skymodel::rgb::{Channel, SkyParams, SkyState};

/// The reference renderer's sun disk, degrees across, at its default size.
pub const SUN_SIZE: f32 = 0.51;

/// Elevations of SUN_TABLE's columns, degrees.
const SUN_ELEVATIONS: [f32; 29] = [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 12.0, 15.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0, 65.0, 70.0, 75.0, 80.0, 90.0];
/// The reference renderer's sun, as measured: irradiance in linear Rec.709 for turbidity 1 to 10 (rows) at
/// SUN_ELEVATIONS (columns), for its disk of 0.51 degrees at intensity 1. A low sun is outside Rec.709, so some blues are
/// below zero: they come back positive in a wider rendering space.
#[rustfmt::skip]
const SUN_TABLE: [[[f32; 3]; 29]; 10] = [
    [[1.52116e-01, 1.98890e-02, -4.62967e-03], [2.12850e-01, 3.62883e-02, -6.49667e-03], [2.79124e-01, 5.86623e-02, -7.93516e-03], [3.45900e-01, 8.59474e-02, -8.29005e-03], [4.10806e-01, 1.17060e-01, -7.04131e-03], [4.73309e-01, 1.51135e-01, -3.87782e-03], [5.30420e-01, 1.86400e-01, 1.38742e-03], [6.33463e-01, 2.59212e-01, 1.83485e-02], [7.19695e-01, 3.30216e-01, 4.25166e-02], [7.91358e-01, 3.96459e-01, 7.22858e-02], [8.50123e-01, 4.56569e-01, 1.05135e-01], [9.01761e-01, 5.12478e-01, 1.40354e-01], [9.79960e-01, 6.05549e-01, 2.10955e-01], [1.03833e+00, 6.80992e-01, 2.78674e-01], [1.10178e+00, 7.68909e-01, 3.69483e-01], [1.17012e+00, 8.70642e-01, 4.91742e-01], [1.21257e+00, 9.37367e-01, 5.83231e-01], [1.24036e+00, 9.83561e-01, 6.51843e-01], [1.26235e+00, 1.01961e+00, 7.06806e-01], [1.27904e+00, 1.04669e+00, 7.50071e-01], [1.29181e+00, 1.06781e+00, 7.84608e-01], [1.29921e+00, 1.08172e+00, 8.09634e-01], [1.30663e+00, 1.09443e+00, 8.31472e-01], [1.31170e+00, 1.10367e+00, 8.48195e-01], [1.31634e+00, 1.11159e+00, 8.62128e-01], [1.31979e+00, 1.11748e+00, 8.72671e-01], [1.32091e+00, 1.12047e+00, 8.79207e-01], [1.32469e+00, 1.12559e+00, 8.86660e-01], [1.32469e+00, 1.12559e+00, 8.86660e-01]],
    [[7.45627e-02, 9.04202e-03, -2.20706e-03], [1.29848e-01, 2.10984e-02, -3.88215e-03], [1.93528e-01, 3.93130e-02, -5.40329e-03], [2.60045e-01, 6.29585e-02, -6.15151e-03], [3.25797e-01, 9.08908e-02, -5.53182e-03], [3.89715e-01, 1.22297e-01, -3.15693e-03], [4.49052e-01, 1.55479e-01, 1.16961e-03], [5.57066e-01, 2.25334e-01, 1.60053e-02], [6.48066e-01, 2.94581e-01, 3.81602e-02], [7.24730e-01, 3.60155e-01, 6.59388e-02], [7.87975e-01, 4.20203e-01, 9.71461e-02], [8.43575e-01, 4.76323e-01, 1.30968e-01], [9.28713e-01, 5.70986e-01, 1.99518e-01], [9.92797e-01, 6.48261e-01, 2.65817e-01], [1.06273e+00, 7.39009e-01, 3.56000e-01], [1.13877e+00, 8.44717e-01, 4.77932e-01], [1.18610e+00, 9.15035e-01, 5.69867e-01], [1.21740e+00, 9.63412e-01, 6.39170e-01], [1.24225e+00, 1.00143e+00, 6.94875e-01], [1.26072e+00, 1.03001e+00, 7.38643e-01], [1.27503e+00, 1.05238e+00, 7.73658e-01], [1.28337e+00, 1.06728e+00, 7.99482e-01], [1.29186e+00, 1.08079e+00, 8.21586e-01], [1.29771e+00, 1.09050e+00, 8.38654e-01], [1.30282e+00, 1.09902e+00, 8.52730e-01], [1.30668e+00, 1.10537e+00, 8.63602e-01], [1.30815e+00, 1.10870e+00, 8.70358e-01], [1.31225e+00, 1.11393e+00, 8.78038e-01], [1.31225e+00, 1.11393e+00, 8.78038e-01]],
    [[2.30374e-02, 2.46055e-03, -6.50350e-04], [5.73849e-02, 8.61504e-03, -1.65978e-03], [1.05881e-01, 2.03343e-02, -2.88645e-03], [1.62365e-01, 3.76432e-02, -3.75274e-03], [2.22150e-01, 5.99634e-02, -3.71239e-03], [2.82824e-01, 8.63227e-02, -2.26493e-03], [3.41126e-01, 1.15265e-01, 8.93145e-04], [4.50200e-01, 1.78762e-01, 1.28520e-02], [5.44999e-01, 2.43817e-01, 3.18187e-02], [6.26620e-01, 3.07358e-01, 5.66038e-02], [6.95057e-01, 3.66312e-01, 8.52903e-02], [7.55586e-01, 4.22137e-01, 1.16792e-01], [8.49859e-01, 5.18198e-01, 1.81967e-01], [9.21939e-01, 5.97619e-01, 2.46041e-01], [1.00125e+00, 6.92126e-01, 3.34428e-01], [1.08860e+00, 8.03915e-01, 4.55973e-01], [1.14376e+00, 8.78796e-01, 5.48581e-01], [1.18045e+00, 9.31396e-01, 6.18762e-01], [1.20955e+00, 9.72074e-01, 6.75704e-01], [1.23080e+00, 1.00308e+00, 7.20317e-01], [1.24750e+00, 1.02728e+00, 7.56472e-01], [1.25790e+00, 1.04390e+00, 7.82770e-01], [1.26787e+00, 1.05863e+00, 8.05655e-01], [1.27474e+00, 1.06944e+00, 8.23182e-01], [1.28090e+00, 1.07865e+00, 8.37669e-01], [1.28543e+00, 1.08551e+00, 8.48837e-01], [1.28747e+00, 1.08931e+00, 8.55921e-01], [1.29187e+00, 1.09484e+00, 8.63684e-01], [1.29187e+00, 1.09484e+00, 8.63684e-01]],
    [[3.33790e-03, 2.83685e-04, -8.72379e-05], [1.49817e-02, 1.96448e-03, -4.10863e-04], [3.91790e-02, 6.83523e-03, -1.02186e-03], [7.46730e-02, 1.61377e-02, -1.67219e-03], [1.18219e-01, 3.01351e-02, -1.92535e-03], [1.66671e-01, 4.84863e-02, -1.30724e-03], [2.16615e-01, 7.02997e-02, 5.54514e-04], [3.16885e-01, 1.21948e-01, 8.95172e-03], [4.09863e-01, 1.78585e-01, 2.36576e-02], [4.92756e-01, 2.36450e-01, 4.41619e-02], [5.65170e-01, 2.92222e-01, 6.86935e-02], [6.30025e-01, 3.46206e-01, 9.66364e-02], [7.34368e-01, 4.41496e-01, 1.56164e-01], [8.15694e-01, 5.22646e-01, 2.16625e-01], [9.07549e-01, 6.21498e-01, 3.01817e-01], [1.01052e+00, 7.40703e-01, 4.21831e-01], [1.07689e+00, 8.22452e-01, 5.15136e-01], [1.12199e+00, 8.80362e-01, 5.86694e-01], [1.15716e+00, 9.25661e-01, 6.44950e-01], [1.18315e+00, 9.60314e-01, 6.91093e-01], [1.20360e+00, 9.87444e-01, 7.28378e-01], [1.21700e+00, 1.00615e+00, 7.56028e-01], [1.22908e+00, 1.02297e+00, 7.79839e-01], [1.23793e+00, 1.03524e+00, 7.98236e-01], [1.24564e+00, 1.04568e+00, 8.13501e-01], [1.25131e+00, 1.05350e+00, 8.25262e-01], [1.25426e+00, 1.05794e+00, 8.32750e-01], [1.25915e+00, 1.06397e+00, 8.40624e-01], [1.25915e+00, 1.06397e+00, 8.40624e-01]],
    [[2.60647e-04, 1.66170e-05, -6.03411e-06], [2.95740e-03, 3.22362e-04, -7.54179e-05], [1.24301e-02, 1.94685e-03, -3.13465e-04], [3.11911e-02, 6.20079e-03, -6.69818e-04], [5.87430e-02, 1.40190e-02, -9.22278e-04], [9.31679e-02, 2.57078e-02, -7.00251e-04], [1.31875e-01, 4.09458e-02, 3.49820e-04], [2.16165e-01, 8.04226e-02, 5.99801e-03], [3.00597e-01, 1.27381e-01, 1.71557e-02], [3.79936e-01, 1.78079e-01, 3.36497e-02], [4.51735e-01, 2.28847e-01, 5.43622e-02], [5.17613e-01, 2.79169e-01, 7.86160e-02], [6.27230e-01, 3.71474e-01, 1.32540e-01], [7.14725e-01, 4.52205e-01, 1.88807e-01], [8.16068e-01, 5.52981e-01, 2.70154e-01], [9.32674e-01, 6.78079e-01, 3.87831e-01], [1.00921e+00, 7.65645e-01, 4.81186e-01], [1.06223e+00, 8.28734e-01, 5.53995e-01], [1.10284e+00, 8.78106e-01, 6.13403e-01], [1.13396e+00, 9.16056e-01, 6.60995e-01], [1.15789e+00, 9.45981e-01, 6.99393e-01], [1.17422e+00, 9.67212e-01, 7.28149e-01], [1.18889e+00, 9.85604e-01, 7.53057e-01], [1.19956e+00, 9.99640e-01, 7.72158e-01], [1.20855e+00, 1.01129e+00, 7.88102e-01], [1.21536e+00, 1.02006e+00, 8.00419e-01], [1.21921e+00, 1.02535e+00, 8.08265e-01], [1.22466e+00, 1.03182e+00, 8.16418e-01], [1.22466e+00, 1.03182e+00, 8.16418e-01]],
    [[1.48824e-05, 1.47154e-06, -6.50061e-09], [5.70412e-04, 5.10529e-05, -1.27956e-05], [4.48804e-03, 6.29261e-04, -1.07963e-04], [1.51320e-02, 2.81392e-03, -3.18139e-04], [3.37488e-02, 7.66524e-03, -5.17037e-04], [5.95327e-02, 1.57840e-02, -4.40728e-04], [9.05713e-02, 2.71802e-02, 2.28352e-04], [1.62904e-01, 5.90005e-02, 4.47254e-03], [2.39322e-01, 9.93767e-02, 1.35352e-02], [3.14215e-01, 1.44636e-01, 2.76586e-02], [3.84041e-01, 1.91521e-01, 4.59103e-02], [4.48921e-01, 2.38925e-01, 6.78582e-02], [5.59489e-01, 3.27782e-01, 1.17591e-01], [6.50117e-01, 4.07322e-01, 1.70871e-01], [7.56230e-01, 5.08560e-01, 2.49312e-01], [8.80328e-01, 6.36296e-01, 3.65156e-01], [9.63346e-01, 7.27207e-01, 4.58285e-01], [1.02114e+00, 7.93446e-01, 5.31679e-01], [1.06586e+00, 8.45357e-01, 5.91725e-01], [1.09978e+00, 8.85520e-01, 6.40045e-01], [1.12640e+00, 9.17211e-01, 6.79272e-01], [1.14447e+00, 9.40059e-01, 7.08924e-01], [1.16046e+00, 9.59877e-01, 7.34254e-01], [1.17253e+00, 9.74835e-01, 7.54014e-01], [1.18271e+00, 9.87376e-01, 7.70405e-01], [1.19031e+00, 9.96781e-01, 7.82939e-01], [1.19466e+00, 1.00253e+00, 7.91108e-01], [1.20033e+00, 1.00928e+00, 7.99506e-01], [1.20033e+00, 1.00928e+00, 7.99506e-01]],
    [[2.47570e-06, 8.31231e-07, 1.96751e-07], [4.34232e-05, 3.44711e-06, -5.33233e-07], [8.34151e-04, 9.94653e-05, -1.85293e-05], [4.61394e-03, 7.71020e-04, -9.23993e-05], [1.35355e-02, 2.82509e-03, -1.97144e-04], [2.83667e-02, 7.04932e-03, -1.96613e-04], [4.86717e-02, 1.38149e-02, 1.29133e-04], [1.01954e-01, 3.54202e-02, 2.75469e-03], [1.64496e-01, 6.59524e-02, 9.15713e-03], [2.29821e-01, 1.02760e-01, 1.99590e-02], [2.93433e-01, 1.42841e-01, 3.47446e-02], [3.54806e-01, 1.84689e-01, 5.31229e-02], [4.63585e-01, 2.66748e-01, 9.65609e-02], [5.55378e-01, 3.42891e-01, 1.44934e-01], [6.66777e-01, 4.42701e-01, 2.18626e-01], [8.00499e-01, 5.72790e-01, 3.30423e-01], [8.91765e-01, 6.68044e-01, 4.22762e-01], [9.56861e-01, 7.38472e-01, 4.96612e-01], [1.00702e+00, 7.94022e-01, 5.57661e-01], [1.04550e+00, 8.37472e-01, 6.07130e-01], [1.07553e+00, 8.71909e-01, 6.47382e-01], [1.09701e+00, 8.97011e-01, 6.78109e-01], [1.11561e+00, 9.18688e-01, 7.04252e-01], [1.12937e+00, 9.35241e-01, 7.24989e-01], [1.14095e+00, 9.48826e-01, 7.42045e-01], [1.14986e+00, 9.59289e-01, 7.55042e-01], [1.15516e+00, 9.65876e-01, 7.63693e-01], [1.16149e+00, 9.73065e-01, 7.72344e-01], [1.16149e+00, 9.73065e-01, 7.72344e-01]],
    [[1.72586e-06, 5.34439e-07, 1.93171e-07], [2.96773e-06, 9.73043e-07, 2.94811e-07], [5.76706e-05, 5.72647e-06, -7.58578e-07], [6.58386e-04, 9.30242e-05, -1.20105e-05], [3.02769e-03, 5.50305e-04, -4.14411e-05], [8.41897e-03, 1.86528e-03, -5.39353e-05], [1.75187e-02, 4.52592e-03, 4.97370e-05], [4.71316e-02, 1.52689e-02, 1.24197e-03], [8.85356e-02, 3.35475e-02, 4.79419e-03], [1.37096e-01, 5.84566e-02, 1.16347e-02], [1.88385e-01, 8.79990e-02, 2.18878e-02], [2.40769e-01, 1.20890e-01, 3.54717e-02], [3.39723e-01, 1.89798e-01, 6.99177e-02], [4.28611e-01, 2.57980e-01, 1.10704e-01], [5.41665e-01, 3.52185e-01, 1.76017e-01], [6.84194e-01, 4.81712e-01, 2.80403e-01], [7.85384e-01, 5.80616e-01, 3.70165e-01], [8.59570e-01, 6.55915e-01, 4.43810e-01], [9.17411e-01, 7.16299e-01, 5.05690e-01], [9.61916e-01, 7.63745e-01, 5.56212e-01], [9.97070e-01, 8.01815e-01, 5.98031e-01], [1.02302e+00, 8.30351e-01, 6.30025e-01], [1.04490e+00, 8.54642e-01, 6.57768e-01], [1.06170e+00, 8.73394e-01, 6.79423e-01], [1.07561e+00, 8.88820e-01, 6.97357e-01], [1.08619e+00, 9.00702e-01, 7.11270e-01], [1.09295e+00, 9.08367e-01, 7.20662e-01], [1.10016e+00, 9.16211e-01, 7.29529e-01], [1.10016e+00, 9.16211e-01, 7.29529e-01]],
    [[1.16108e-06, 3.58995e-07, 1.63327e-07], [1.64587e-06, 6.73970e-07, 2.65555e-07], [3.32702e-06, 1.06576e-06, 3.28328e-07], [3.20936e-05, 4.61229e-06, -1.13556e-07], [2.65591e-04, 4.01590e-05, -2.46773e-06], [1.14808e-03, 2.11665e-04, -5.88994e-06], [3.25247e-03, 7.17450e-04, 9.20292e-06], [1.32231e-02, 3.80588e-03, 3.32834e-04], [3.18426e-02, 1.09826e-02, 1.66007e-03], [5.83926e-02, 2.30343e-02, 4.79472e-03], [9.06313e-02, 3.95267e-02, 1.02205e-02], [1.26894e-01, 5.99951e-02, 1.81909e-02], [2.03436e-01, 1.08253e-01, 4.09372e-02], [2.79390e-01, 1.61345e-01, 7.08959e-02], [3.84252e-01, 2.41521e-01, 1.22890e-01], [5.27759e-01, 3.62165e-01, 2.13836e-01], [6.36838e-01, 4.60928e-01, 2.97212e-01], [7.19956e-01, 5.39371e-01, 3.68693e-01], [7.86053e-01, 6.04040e-01, 4.30285e-01], [8.38292e-01, 6.56033e-01, 4.81435e-01], [8.80030e-01, 6.98329e-01, 5.24360e-01], [9.11406e-01, 7.30855e-01, 5.58248e-01], [9.38205e-01, 7.58458e-01, 5.87332e-01], [9.58928e-01, 7.80114e-01, 6.10424e-01], [9.75918e-01, 7.97851e-01, 6.29574e-01], [9.88820e-01, 8.11676e-01, 6.44407e-01], [9.97454e-01, 8.20891e-01, 6.54703e-01], [1.00574e+00, 8.29548e-01, 6.63978e-01], [1.00574e+00, 8.29548e-01, 6.63978e-01]],
    [[6.45774e-07, 2.22621e-07, 1.29511e-07], [9.70777e-07, 4.06453e-07, 1.90209e-07], [1.56021e-06, 6.35130e-07, 2.41294e-07], [2.71131e-06, 9.99775e-07, 3.20084e-07], [8.36027e-06, 1.87448e-06, 3.69163e-07], [4.96799e-05, 7.96441e-06, 4.69585e-07], [2.14552e-04, 3.75090e-05, 1.65128e-06], [1.63156e-03, 3.88540e-04, 4.05915e-05], [5.88831e-03, 1.74147e-03, 2.91190e-04], [1.42928e-02, 4.94021e-03, 1.10604e-03], [2.70739e-02, 1.05460e-02, 2.90803e-03], [4.40786e-02, 1.88902e-02, 6.06000e-03], [8.72584e-02, 4.28493e-02, 1.69784e-02], [1.37831e-01, 7.43256e-02, 3.39452e-02], [2.17915e-01, 1.29576e-01, 6.80528e-02], [3.43997e-01, 2.26061e-01, 1.36680e-01], [4.50741e-01, 3.14673e-01, 2.06818e-01], [5.37331e-01, 3.90728e-01, 2.71609e-01], [6.09388e-01, 4.55916e-01, 3.29545e-01], [6.67842e-01, 5.10335e-01, 3.79616e-01], [7.15922e-01, 5.55871e-01, 4.22563e-01], [7.53304e-01, 5.92083e-01, 4.57379e-01], [7.84987e-01, 6.22788e-01, 4.87385e-01], [8.10262e-01, 6.47485e-01, 5.11586e-01], [8.30787e-01, 6.67780e-01, 5.31810e-01], [8.46744e-01, 6.83562e-01, 5.47798e-01], [8.57810e-01, 6.94556e-01, 5.58873e-01], [8.67353e-01, 7.04195e-01, 5.68604e-01], [8.67353e-01, 7.04195e-01, 5.68604e-01]],
];

/// The sun's irradiance at normal incidence in linear Rec.709, the reference renderer's units, for a solar elevation
/// (radians, above the horizon) and turbidity, at intensity 1. It does not depend on the disk's size: a bigger disk
/// is dimmer. Interpolated in the measured table, in log space where both neighbours have light.
pub fn sun_irradiance(elevation: f32, turbidity: f32) -> Vec3 {
    let e = elevation.to_degrees().clamp(0.0, 90.0);
    let i = SUN_ELEVATIONS.partition_point(|&x| x <= e).clamp(1, SUN_ELEVATIONS.len() - 1);
    let fe = ((e - SUN_ELEVATIONS[i - 1]) / (SUN_ELEVATIONS[i] - SUN_ELEVATIONS[i - 1])).clamp(0.0, 1.0);
    let t = turbidity.clamp(1.0, 10.0) - 1.0;
    let j = (t.floor() as usize).min(8);
    let ft = t - j as f32;
    let at = |row: usize| -> Vec3 {
        let (a, b) = (Vec3::from_array(SUN_TABLE[row][i - 1]), Vec3::from_array(SUN_TABLE[row][i]));
        lerp_light(a, b, fe)
    };
    lerp_light(at(j), at(j + 1), ft)
}

/// Between two measured values: geometric where both are lit (the sun dims exponentially), straight otherwise.
fn lerp_light(a: Vec3, b: Vec3, f: f32) -> Vec3 {
    let one = |a: f32, b: f32| if a > 1e-6 && b > 1e-6 { a * (b / a).powf(f) } else { a + (b - a) * f };
    Vec3::new(one(a.x, b.x), one(a.y, b.y), one(a.z, b.z))
}

/// Parameters for the Hosek-Wilkie atmospheric sky.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct PhysicalSkyParams {
    /// Solar elevation above the horizon, in radians (0 to PI/2).
    pub elevation: f32,
    /// Atmospheric turbidity (1 to 10).
    pub turbidity: f32,
    /// Ground albedo for the red, green and blue channels (0 to 1).
    pub ground_albedo: Vec3,
    /// Direction from the scene towards the sun, in Harold's Y-up space.
    pub sun_direction: Vec3,
    /// Multiplier applied to the sky radiance.
    pub intensity: f32,
    /// RGB tint applied to the sky radiance.
    pub tint: Vec3,
    /// Whether the atmospheric sky is visible.
    pub enabled: bool,
}

impl Default for PhysicalSkyParams {
    fn default() -> Self {
        Self {
            elevation: 45.0_f32.to_radians(),
            turbidity: 3.0,
            ground_albedo: Vec3::splat(0.1),
            sun_direction: Vec3::new(0.0, 0.707_106_77, -0.707_106_77),
            intensity: 1.0,
            tint: Vec3::ONE,
            enabled: true,
        }
    }
}

/// A prepared Hosek-Wilkie sky. Rebuild this when atmospheric parameters
/// change; evaluating radiance does not allocate or rebuild the model.
#[derive(Clone, Debug)]
pub struct PhysicalSky {
    state: SkyState,
    sun_direction: Vec3,
    intensity: f32,
    tint: Vec3,
    enabled: bool,
    /// Linear Rec.709, the model's space, into the rendering space.
    to_render: Mat3,
}

impl PhysicalSky {
    /// Construct a sky and precompute the Hosek-Wilkie coefficients.
    ///
    /// Invalid atmospheric parameters are reported by `hw-skymodel`.
    /// A zero-length sun direction is rejected by substituting world up;
    /// callers translating the reference's node should supply the correctly
    /// transformed direction.
    pub fn new(params: PhysicalSkyParams) -> Result<Self, hw_skymodel::rgb::Error> {
        let state = SkyState::new(&SkyParams {
            elevation: params.elevation,
            turbidity: params.turbidity,
            albedo: [
                params.ground_albedo.x.clamp(0.0, 1.0),
                params.ground_albedo.y.clamp(0.0, 1.0),
                params.ground_albedo.z.clamp(0.0, 1.0),
            ],
        })?;

        let sun_direction = if params.sun_direction.length_squared() > 1.0e-12 {
            params.sun_direction.normalize()
        } else {
            Vec3::Y
        };

        Ok(Self {
            state,
            sun_direction,
            intensity: params.intensity.max(0.0),
            tint: params.tint.max(Vec3::ZERO),
            enabled: params.enabled,
            to_render: crate::color::current().from_rec709().unwrap_or(Mat3::IDENTITY),
        })
    }

    /// The sun's irradiance at normal incidence in the rendering space, before tints and intensities, for the
    /// elevation and turbidity this sky was made with.
    pub fn sun_irradiance(&self, elevation: f32, turbidity: f32) -> Vec3 {
        (self.to_render * sun_irradiance(elevation, turbidity)).max(Vec3::ZERO)
    }

    /// Evaluate incoming sky radiance for a world-space direction.
    ///
    /// `direction` is a direction pointing outwards from the shaded point.
    /// The returned value is RGB radiance before the dome light's own
    /// intensity/exposure multiplier.
    #[inline]
    pub fn radiance(&self, direction: Vec3) -> Vec3 {
        if !self.enabled || direction.length_squared() <= 1.0e-12 {
            return Vec3::ZERO;
        }

        let direction = direction.normalize();

        // Hosek-Wilkie's skylight function describes the sky hemisphere: below
        // the horizon the zenith angle stays at the horizon's, as the reference's
        // renderer shows it, and the angle to the sun is the direction's own.
        let theta = direction.y.clamp(0.0, 1.0).acos();
        let gamma = direction
            .dot(self.sun_direction)
            .clamp(-1.0, 1.0)
            .acos();

        let rgb = Vec3::new(
            self.state.radiance(theta, gamma, Channel::R),
            self.state.radiance(theta, gamma, Channel::G),
            self.state.radiance(theta, gamma, Channel::B),
        );

        (self.to_render * (rgb / UNITS) * self.tint * self.intensity).max(Vec3::ZERO)
    }

    /// The normalized sun direction used by this sky.
    pub fn sun_direction(&self) -> Vec3 {
        self.sun_direction
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_sky_produces_finite_nonnegative_rgb() {
        let sky = PhysicalSky::new(PhysicalSkyParams::default()).unwrap();
        let value = sky.radiance(Vec3::Y);
        assert!(value.is_finite());
        assert!(value.min_element() >= 0.0);
        assert!(value.max_element() > 0.0);
    }

    #[test]
    fn below_horizon_is_the_horizon_by_its_angle_to_the_sun() {
        let sky = PhysicalSky::new(PhysicalSkyParams::default()).unwrap();
        let down = sky.radiance(Vec3::NEG_Y);
        assert!(down.min_element() > 0.0, "not black: {down}");
        // Straight down and nearly so, with the same angle to the sun, match.
        let sun = sky.sun_direction();
        let side = Vec3::new(sun.x, 0.0, sun.z).normalize_or_zero().cross(Vec3::Y);
        let near = (Vec3::NEG_Y + side * 0.05).normalize();
        assert!((sky.radiance(near) - down).length() / down.length() < 0.05);
    }

    #[test]
    fn the_sun_is_the_measured_one_between_and_on_the_table() {
        // Measured at elevation 45, turbidity 3: centre radiance 22344 20597 16537 in ACEScg, which over the disk is
        // 1.247 1.027 0.756 in Rec.709.
        let e = sun_irradiance(45f32.to_radians(), 3.0);
        assert!((e - Vec3::new(1.247, 1.027, 0.756)).abs().max_element() < 0.005, "{e}");
        // Brighter higher up, dimmer through a hazier sky, and dark when it sets in the haziest.
        assert!(sun_irradiance(60f32.to_radians(), 3.0).y > sun_irradiance(30f32.to_radians(), 3.0).y);
        assert!(sun_irradiance(45f32.to_radians(), 6.0).y < e.y);
        assert!(sun_irradiance(0.0, 10.0).length() < 1e-4);
        // Between table entries it stays between them.
        let (a, b, m) = (sun_irradiance(10f32.to_radians(), 3.0), sun_irradiance(12f32.to_radians(), 3.0), sun_irradiance(11f32.to_radians(), 3.0));
        assert!(m.y > a.y && m.y < b.y);
    }

    #[test]
    fn the_zenith_is_in_the_reference_renderers_units() {
        // The reference's zenith for the default sky with no sun, in ACEScg: 0.0290 0.0358 0.0686, which is about
        // 0.0213 0.0366 0.0742 in linear Rec.709. Compared in whatever the rendering space is here.
        let sky = PhysicalSky::new(PhysicalSkyParams::default()).unwrap();
        let z = sky.radiance(Vec3::Y);
        let want = crate::color::current().from_rec709().unwrap_or(Mat3::IDENTITY) * Vec3::new(0.0213, 0.0366, 0.0742);
        assert!(((z - want) / want).abs().max_element() < 0.05, "{z} vs {want}");
    }

    #[test]
    fn disabled_sky_is_black() {
        let sky = PhysicalSky::new(PhysicalSkyParams {
            enabled: false,
            ..PhysicalSkyParams::default()
        })
        .unwrap();
        assert_eq!(sky.radiance(Vec3::Y), Vec3::ZERO);
    }

    #[test]
    fn intensity_scales_radiance() {
        let params = PhysicalSkyParams::default();
        let a = PhysicalSky::new(params).unwrap().radiance(Vec3::Y);
        let b = PhysicalSky::new(PhysicalSkyParams {
            intensity: 2.0,
            ..params
        })
        .unwrap()
        .radiance(Vec3::Y);
        assert!((b - a * 2.0).length() < 1.0e-5);
    }

    #[test]
    fn zero_sun_direction_falls_back_to_up() {
        let sky = PhysicalSky::new(PhysicalSkyParams {
            sun_direction: Vec3::ZERO,
            ..PhysicalSkyParams::default()
        })
        .unwrap();
        assert_eq!(sky.sun_direction(), Vec3::Y);
    }
}
