# Tutorial: check a rebuilt part against its scan

This walks through one full check, using a scan of a steering knuckle and a CAD model rebuilt from it. It takes about five minutes, mostly waiting for a large scan to measure.

If you have not installed the plugin yet, start with [Install](../README.md#install). When it is ready, it is listed in **Preferences > Plugins**:

<img width="620" alt="The plugin listed in Preferences, Plugins" src="images/install.png">

## 1. Bring in both parts

Open a design that holds the scan and the model, or import both into one. They must already line up, because the plugin measures them where they are and does not move them.

| The scan | The rebuilt model |
|---|---|
| ![Scan mesh](images/scan.png) | ![CAD model](images/model.png) |

## 2. Pick what to compare

On the **Inspect** tab, press **Surface Deviation**.

![The Surface Deviation and Show Last Map buttons](images/button.png)

1. **Reference** is ready for a pick. Click the scan, in the view or in the Browser.
2. Click the **Test item** field, then click the model. When two parts overlap, the Browser is the easier place to pick.
3. **Color the** chooses which part gets the colors. Start with **Reference**.
4. **Results folder** must be the folder you chose when installing. The plugin remembers it after the first time.

![Both parts picked and the settings filled in](images/tutorial-pick.png)

## 3. Set the ranges

| Setting | What it does | In these pictures |
|---|---|---|
| **Upper limit** | Where the color reaches full red | 0.15 mm |
| **Tolerance** | Anything this close counts as on target | 0.02 mm |
| **Lower limit** | Where the color reaches full blue | -0.15 mm |

These values are much tighter than most parts need. They are used here so the pictures show the whole color range. For a real check, enter the tolerance your part has to meet. The default is 0.25 mm, with limits at ±1.25 mm.

You can change all of these later without measuring again.

## 4. Measure, then show the map

Press **Measure**. This scan has 5 million triangles and takes about 3 minutes. Smaller parts take seconds.

When it is done, the plugin asks **Ready. Show the map?** Press **Apply**.

![The prompt that shows the map](images/tutorial-prompt.png)

## 5. Read the result

The map replaces the two parts in the view, and the results panel opens beside it.

![The colored scan with the results panel](images/tutorial-map.png)

- **Green** is within tolerance.
- **Yellow, red and dark red** mean the scan is outside the model, so the model is missing material.
- **Cyan, blue and navy** mean the model has extra material.

In the panel:

| Result | Meaning |
|---|---|
| **Tolerance**, **Color limits** | The settings behind this map |
| **Within tolerance** | How much of the colored surface is close enough |
| **Above**, **Below** | How much is out of tolerance on each side |
| **Past the limits** | How much is beyond the upper or lower limit |
| **Median**, **95 % are within**, **RMS** | The typical size of the deviation |
| **Highest**, **Lowest** | The largest deviation on each side. Scroll down to see them |

On this knuckle, the raised lettering and the rough casting around the neck stand out, because the model was built smooth there. The holes stand out too, because the scan is poor inside them.

## 6. Adjust the colors or tolerance

Press **Colors…**, change what you like, press **Apply**, then **Apply** again to show the new map. The percentages are counted again for the new tolerance.

![The Deviation Colors dialog beside the map](images/tutorial-colors.png)

Each color opens a list of swatches. Choose **Custom color** at the end of the list to type your own code, such as `#55C864`.

<img width="300" alt="Choosing a color from the swatches" src="images/swatches.png">

## 7. Check the other side

Coloring the scan shows what the model is missing. Coloring the model shows where the model itself is off, and which areas could not be checked. Do both for a full check.

Press **Surface Deviation** again, pick the same two parts, set **Color the** to **Test item**, and measure.

![The colored model, with magenta where the scan has no data](images/tutorial-model.png)

**Magenta** means there is no reference data. The scanner could not see into these holes, so there is nothing to compare with. These areas are left out of the percentages, and **No reference data** shows how much of the part they cover.

## 8. Bring your parts back

- **Unhide bodies** shows your parts together with the map. **Hide bodies** hides them again.
- **Clear map, unhide bodies** removes the map and brings the parts back.
- **Show Last Map** on the **Inspect** tab brings back the last measurement, even after restarting SolidCraft.

![The map with the bodies unhidden](images/tutorial-unhide.png)

## If something goes wrong

| What you see | What to do |
|---|---|
| **Measure** is gray | The note in the dialog says which field is missing |
| It asks you to choose the folder you approved | The results folder is not the one from the install. To change it, remove the plugin and install it again |
| "Nothing has been measured yet" | Measure once with **Surface Deviation**. **Show Last Map** needs a finished measurement |
| The results panel is empty after a restart | Press **Show Last Map** |
| Almost everything is red or blue | The parts probably do not line up, or one is in the wrong units |
